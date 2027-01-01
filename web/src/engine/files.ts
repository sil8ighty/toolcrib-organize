// STL, 3MF and STEP files, and the checks each must pass first.
import { strToU8, zipSync } from 'fflate'
import type { Exported } from './exact.worker.ts'
import type { Part, Zone } from './types.ts'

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
export const lay = (m: Plain, part: { role: string; bed?: number[] }, flip: boolean): Plain => dropped([turned(m, part, flip)])[0]
/** Lays a part together with the sections that are joined to it. */
export const layAll = (all: { mesh: Plain; part: { role: string; bed?: number[] } }[], flip: boolean): Plain[] => dropped(all.map(a => turned(a.mesh, all[0].part, flip)))

function dropped(all: Plain[]): Plain[] {
  let low = Infinity
  for (const { positions: p } of all) for (let i = 2; i < p.length; i += 3) low = Math.min(low, p[i])
  for (const { positions: p } of all) for (let i = 2; i < p.length; i += 3) p[i] -= low
  return all
}

function turned(m: Plain, part: { role: string; bed?: number[] }, flip: boolean): Plain {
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
  return { positions: p, indices: m.indices }
}

/** Each body followed by what stands on it, in its own group. */
export function grouped<T extends { role: string }>(items: T[]): T[][] {
  const out: T[][] = []
  for (const i of items) if (rides(i.role) && out.length) out.at(-1)!.push(i); else out.push([i])
  return out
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

export interface Item { name: string; role: Part['role']; zone?: Zone; count: number; mesh: Plain; color?: string }
/** Slicers read which filament a section gets in different ways. "bambu" is for Bambu Studio, OrcaSlicer and most others. */
export type Slicer = 'bambu' | 'prusa'

/** One 3MF with every part laid out. Sections stay joined to their body, each on its own filament. */
export function threemf(items: Item[], slicer: Slicer = 'bambu', order?: string[]): Uint8Array {
  const color = (i: { color?: string }) => i.color && /^#[0-9a-f]{6}$/i.test(i.color) ? i.color.toLowerCase() : '#d3d4d9'
  const spool = [...(order ?? [])], use = (i: Item) => { const c = color(i); return (spool.includes(c) ? spool.indexOf(c) : spool.push(c) - 1) + 1 }
  const sets = grouped(items).map(g => g.map(i => ({ i, n: use(i) })))
  const objects: string[] = [], build: string[] = [], config: string[] = []
  // The first numbers belong to the colors.
  let id = spool.length + 1, x = 0
  const meta = (key: string, value: string | number, type = '') => `<metadata ${type && `type="${type}" `}key="${key}" value="${esc(String(value))}"/>`
  const object = (name: string, meshes: Plain[], group?: number) => {
    const v: string[] = [], t: string[] = []
    let first = 0
    for (const { positions: p, indices: q } of meshes) {
      for (let i = 0; i < p.length; i += 3) v.push(`<vertex x="${f(p[i])}" y="${f(p[i + 1])}" z="${f(p[i + 2])}"/>`)
      for (let i = 0; i < q.length; i += 3) t.push(`<triangle v1="${q[i] + first}" v2="${q[i + 1] + first}" v3="${q[i + 2] + first}"/>`)
      first += p.length / 3
    }
    objects.push(`<object id="${id}" type="model" name="${esc(name)}"${group ? ` pid="${group}" pindex="0"` : ''}><mesh><vertices>${v.join('')}</vertices><triangles>${t.join('')}</triangles></mesh></object>`)
    return id++
  }
  for (const all of sets) {
    const host = all[0].i, { lo, hi } = all.map(a => bounds(a.i.mesh.positions)).reduce((a, b) => ({ lo: a.lo.map((v, k) => Math.min(v, b.lo[k])), hi: a.hi.map((v, k) => Math.max(v, b.hi[k])) }))
    const parts = slicer === 'bambu' ? all.map(a => object(a.i.name, [a.i.mesh], a.n)) : []
    for (let n = 0; n < host.count; n++) {
      const name = host.count > 1 ? `${host.name} ${n + 1}` : host.name
      let obj: number
      // Every copy is an object of its own, or the slicer forgets its sections.
      if (slicer === 'bambu') {
        obj = id++
        objects.push(`<object id="${obj}" type="model" name="${esc(name)}"><components>${parts.map(p => `<component objectid="${p}"/>`).join('')}</components></object>`)
        config.push(`<object id="${obj}">${meta('name', name)}${meta('extruder', all[0].n)}${all.map((a, k) => `<part id="${parts[k]}" subtype="normal_part">${meta('name', a.i.name)}${meta('extruder', a.n)}</part>`).join('')}</object>`)
      } else {
        obj = object(name, all.map(a => a.i.mesh))
        let at = 0
        config.push(`<object id="${obj}" instances_count="1">${meta('name', name, 'object')}${meta('extruder', all[0].n, 'object')}${all.map(a => { const from = at; at += a.i.mesh.indices.length / 3; return `<volume firstid="${from}" lastid="${at - 1}">${meta('name', a.i.name, 'volume')}${meta('extruder', a.n, 'volume')}</volume>` }).join('')}</object>`)
      }
      build.push(`<item objectid="${obj}" transform="1 0 0 0 1 0 0 0 1 ${f(x - lo[0])} ${f(-lo[1])} 0"/>`)
      x += hi[0] - lo[0] + 8
    }
  }
  const head = '<?xml version="1.0" encoding="UTF-8"?>\n'
  const model = `${head}<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02" xmlns:m="http://schemas.microsoft.com/3dmanufacturing/material/2015/02"><metadata name="Application">ToolCrib Organizer</metadata><resources>${spool.map((c, k) => `<m:colorgroup id="${k + 1}"><m:color color="${c.toUpperCase()}FF"/></m:colorgroup>`).join('')}${objects.join('')}</resources><build>${build.join('')}</build></model>`
  return zipSync({
    '[Content_Types].xml': strToU8(`${head}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/><Default Extension="config" ContentType="text/xml"/></Types>`),
    '_rels/.rels': strToU8(`${head}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>`),
    '3D/3dmodel.model': strToU8(model),
    [slicer === 'bambu' ? 'Metadata/model_settings.config' : 'Metadata/Slic3r_PE_model.config']: strToU8(`${head}<config>${config.join('')}</config>`),
  })
}

export interface Check { ok: boolean; text: string }

/** What must be true before a file is offered. The print meshes and the exact
 * solids come from different engines, so each one checks the other. */
export function verify(parts: Part[], e: Exported, print: Printed['check'][]): Check[] {
  const near = (a: number, b: number, tol: number) => Math.abs(a - b) <= tol * Math.max(Math.abs(b), 1)
  const total = e.parts.reduce((s, p) => s + p.facts.volume, 0), solids = e.parts.reduce((s, p) => s + p.facts.solids, 0)
  // A body whose base or rim is apart can be left as several pieces, such as walls.
  const apart = parts.map((p, i) => { const n = parts.slice(i + 1), end = n.findIndex(q => !rides(q.role)); return !rides(p.role) && n.slice(0, end < 0 ? n.length : end).some(q => q.role === 'rim') })
  const bodies = parts.every((p, i) => e.parts[i].facts.valid && (rides(p.role) || (p.role === 'foam' || apart[i] ? e.parts[i].facts.solids > 0 : e.parts[i].facts.solids === 1)))
  // Thin fills on curved walls are flat pieces in a print mesh, a few hundredths off. Each whole group must still agree.
  const thin = (p: Part) => p.zone === 'pattern' || p.zone === 'text' && !p.name.startsWith('Labels')
  const off = parts.map((p, i) => Math.abs(e.parts[i].facts.volume / print[i].volume - 1) * (thin(p) ? 0.06 : 1))
  const sums = grouped(parts.map((p, i) => ({ role: p.role, a: e.parts[i].facts.volume, b: print[i].volume }))).map(g => Math.abs(g.reduce((s, q) => s + q.a, 0) / g.reduce((s, q) => s + q.b, 0) - 1))
  const worst = Math.max(...off, ...sums)
  return [
    { ok: bodies, text: bodies ? solids === parts.length ? 'Each part is one valid solid' : 'Every piece is a valid solid' : 'A part is broken or in separate pieces' },
    { ok: worst < 0.01, text: worst < 0.01 ? `Two engines agree on volume within ${Math.max(worst * 100, 0.01).toFixed(2)}%` : 'The two engines disagree on volume, so something is missing' },
    { ok: e.back.valid && e.back.solids === solids && near(e.back.volume, total, 5e-4), text: 'STEP reads back as the same solids' },
    { ok: print.every(c => c.ok), text: 'Print meshes are closed, with no holes' },
  ]
}
