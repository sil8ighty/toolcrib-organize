// STL, 3MF and STEP files, and the checks each must pass first.
import { strToU8, zipSync } from 'fflate'
import type { Exported } from './exact.worker.ts'
import type { Part } from './types.ts'

export interface Plain { positions: Float32Array; indices: Uint32Array }
export interface Printed { mesh: Plain; check: { ok: boolean; status: string; volume: number } }

/** Joins points with the same coordinates, which is all an STL file can say. */
export function weld(m: Plain): Plain {
  const at = new Map<string, number>(), out: number[] = [], map = new Uint32Array(m.positions.length / 3)
  for (let i = 0; i < map.length; i++) {
    const x = m.positions[i * 3], y = m.positions[i * 3 + 1], z = m.positions[i * 3 + 2]
    const key = `${x},${y},${z}`
    let n = at.get(key)
    if (n === undefined) { at.set(key, n = out.length / 3); out.push(x, y, z) }
    map[i] = n
  }
  const tri: number[] = []
  for (let i = 0; i < m.indices.length; i += 3) {
    const a = map[m.indices[i]], b = map[m.indices[i + 1]], c = map[m.indices[i + 2]]
    if (a !== b && b !== c && a !== c) tri.push(a, b, c)
  }
  return { positions: new Float32Array(out), indices: new Uint32Array(tri) }
}

/** Turns a part the way it should sit on the print bed, resting on zero. */
export function lay(m: Plain, part: { role: string; bed?: number[] }, flip: boolean): Plain {
  const p = new Float32Array(m.positions)
  for (let i = 0; i < p.length; i += 3) {
    const [x, y, z] = [p[i], p[i + 1], p[i + 2]]
    if (part.bed) { const b = part.bed; for (let k = 0; k < 3; k++) p[i + k] = b[k * 3] * x + b[k * 3 + 1] * y + b[k * 3 + 2] * z }
    else if (part.role === 'divider') { p[i] = -z; p[i + 1] = y; p[i + 2] = x }
    // Movable plates lean by LEAN in core/src/bin.rs.
    else if (part.role === 'plate') { const s = Math.sin(25 * Math.PI / 180), c = Math.cos(25 * Math.PI / 180); p[i + 1] = y * s + z * c; p[i + 2] = z * s - y * c }
    else if (part.role === 'card') { p[i + 1] = z; p[i + 2] = -y }
    else if (flip && part.role === 'lid') { p[i + 1] = -y; p[i + 2] = -z }
  }
  let low = Infinity
  for (let i = 2; i < p.length; i += 3) low = Math.min(low, p[i])
  for (let i = 2; i < p.length; i += 3) p[i] -= low
  return { positions: p, indices: m.indices }
}

/** Each body followed by what stands on it, in its own group. */
export function grouped<T extends { role: string }>(items: T[]): T[][] {
  const out: T[][] = []
  for (const i of items) if (rides(i.role) && out.length) out.at(-1)!.push(i); else out.push([i])
  return out
}

/** Puts raised labels in the same file as the body they stand on. */
export const together = <T extends { role: string; mesh: Plain }>(items: T[]): T[] => grouped(items).flatMap(joinedLabel)

function joinedLabel<T extends { role: string; mesh: Plain }>(items: T[]): T[] {
  const label = items.find(i => i.role === 'label'), body = items[0]
  if (!label || body === label) return items
  const n = body.mesh.positions.length, positions = new Float32Array(n + label.mesh.positions.length), t = body.mesh.indices.length, indices = new Uint32Array(t + label.mesh.indices.length)
  positions.set(body.mesh.positions); positions.set(label.mesh.positions, n)
  indices.set(body.mesh.indices); indices.set(label.mesh.indices.map(i => i + n / 3), t)
  return items.filter(i => i !== label).map(i => i === body ? { ...i, mesh: { positions, indices } } : i)
}

export function bounds(p: Float32Array) {
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity]
  for (let i = 0; i < p.length; i++) { lo[i % 3] = Math.min(lo[i % 3], p[i]); hi[i % 3] = Math.max(hi[i % 3], p[i]) }
  return { lo, hi }
}

export function stl(m: Plain): Uint8Array {
  const n = m.indices.length / 3, out = new DataView(new ArrayBuffer(84 + n * 50)), p = m.positions
  new Uint8Array(out.buffer).set(strToU8('ToolCrib Organizer, millimetres'))
  out.setUint32(80, n, true)
  for (let t = 0, o = 84; t < n; t++, o += 50) {
    const [a, b, c] = [0, 1, 2].map(k => m.indices[t * 3 + k] * 3)
    const u = [0, 1, 2].map(k => p[b + k] - p[a + k]), v = [0, 1, 2].map(k => p[c + k] - p[a + k])
    const q = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], l = Math.hypot(...q) || 1
    ;[...q.map(x => x / l), ...[a, b, c].flatMap(i => [p[i], p[i + 1], p[i + 2]])].forEach((x, k) => out.setFloat32(o + k * 4, x, true))
  }
  return new Uint8Array(out.buffer)
}

const esc = (s: string) => s.replace(/[&<>"]/g, c => `&#${c.charCodeAt(0)};`)
const f = (x: number) => +x.toFixed(4)

/** Parts that stand on the first one, in a color of their own. */
export const rides = (role: string) => role === 'label' || role === 'rim'

/** One 3MF with every part laid out. A colored rim or label stays joined to its body. */
export function threemf(items: { name: string; role: Part['role']; count: number; mesh: Plain; color?: string }[]): Uint8Array {
  let id = 2
  const objects: string[] = [], build: string[] = []
  const object = (name: string, mesh: Plain, color: number) => {
    const v: string[] = [], t: string[] = [], p = mesh.positions, q = mesh.indices
    for (let i = 0; i < p.length; i += 3) v.push(`<vertex x="${f(p[i])}" y="${f(p[i + 1])}" z="${f(p[i + 2])}"/>`)
    for (let i = 0; i < q.length; i += 3) t.push(`<triangle v1="${q[i]}" v2="${q[i + 1]}" v3="${q[i + 2]}"/>`)
    objects.push(`<object id="${id}" type="model" name="${esc(name)}" pid="1" pindex="${color}"><mesh><vertices>${v.join('')}</vertices><triangles>${t.join('')}</triangles></mesh></object>`)
    return id++
  }
  const colors = ['Body #D3D4D9FF']
  const tint = (i: { role: string; color?: string }) => {
    const c = i.role === 'rim' ? `Rim ${/^#[0-9a-f]{6}$/i.test(i.color ?? '') ? i.color!.toUpperCase() : '#E8702A'}FF` : 'Label #457B9DFF'
    return colors.includes(c) ? colors.indexOf(c) : colors.push(c) - 1
  }
  let x = 0
  for (const [i, ...own] of grouped(items)) {
    const { lo, hi } = bounds(i.mesh.positions)
    let obj = object(i.name, i.mesh, 0)
    if (i.role === 'print' && own.length) {
      const all = [obj, ...own.map(o => object(o.name, o.mesh, tint(o)))]
      objects.push(`<object id="${id}" type="model" name="${esc(i.name)}"><components>${all.map(o => `<component objectid="${o}"/>`).join('')}</components></object>`)
      obj = id++
    }
    for (let n = 0; n < i.count; n++) {
      build.push(`<item objectid="${obj}" transform="1 0 0 0 1 0 0 0 1 ${f(x - lo[0])} ${f(-lo[1])} 0"/>`)
      x += hi[0] - lo[0] + 8
    }
  }
  const model = `<?xml version="1.0" encoding="UTF-8"?>\n<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"><metadata name="Application">ToolCrib Organizer</metadata><resources><basematerials id="1">${colors.map(c => c.split(' ')).map(([n, c]) => `<base name="${n}" displaycolor="${c}"/>`).join('')}</basematerials>${objects.join('')}</resources><build>${build.join('')}</build></model>`
  return zipSync({
    '[Content_Types].xml': strToU8('<?xml version="1.0" encoding="UTF-8"?>\n<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/></Types>'),
    '_rels/.rels': strToU8('<?xml version="1.0" encoding="UTF-8"?>\n<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>'),
    '3D/3dmodel.model': strToU8(model),
  })
}

export interface Check { ok: boolean; text: string }

/** What must be true before a file is offered. The print meshes and the exact
 * solids come from different engines, so each one checks the other. */
export function verify(parts: Part[], e: Exported, print: Printed['check'][]): Check[] {
  const near = (a: number, b: number, tol: number) => Math.abs(a - b) <= tol * Math.max(Math.abs(b), 1)
  const total = e.parts.reduce((s, p) => s + p.facts.volume, 0), solids = e.parts.reduce((s, p) => s + p.facts.solids, 0)
  const bodies = parts.every((p, i) => e.parts[i].facts.valid && (rides(p.role) || (p.role === 'foam' ? e.parts[i].facts.solids > 0 : e.parts[i].facts.solids === 1)))
  const off = parts.map((_, i) => Math.abs(e.parts[i].facts.volume / print[i].volume - 1))
  const worst = Math.max(...off)
  return [
    { ok: bodies, text: bodies ? solids === parts.length ? 'Each part is one valid solid' : 'Every piece is a valid solid' : 'A part is broken or in separate pieces' },
    { ok: worst < 0.01, text: worst < 0.01 ? `Two engines agree on volume within ${Math.max(worst * 100, 0.01).toFixed(2)}%` : 'The two engines disagree on volume, so something is missing' },
    { ok: e.back.valid && e.back.solids === solids && near(e.back.volume, total, 5e-4), text: 'STEP reads back as the same solids' },
    { ok: print.every(c => c.ok), text: 'Print meshes are closed, with no holes' },
  ]
}
