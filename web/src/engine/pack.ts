// Turns finished designs into checked files.
import { strToU8, zipSync } from 'fflate'
import type { Exported } from './exact.worker.ts'
import type { Assembled } from './solid.ts'
import { bounds, grouped, lay, rides, stl, threemf, together, verify, type Check, type Plain, type Printed } from './files.ts'
import type { P3, Part, Shown } from './types.ts'
import { exacter, mesher } from './workers.ts'

export interface Ready { name: string; role: Part['role']; count: number; mesh: Plain; color?: string }
export interface Checked { items: Ready[]; checks: Check[]; ok: boolean; step: string; volume: number }

/** Builds one design in both engines, compares them, and lays it out to print. */
export async function prepare(parts: Part[], flipLid: boolean): Promise<Checked> {
  const [e, print] = await Promise.all([exacter.call<Exported>('export', { parts }, 180_000), mesher.call<Printed[]>('print', { parts }, 120_000)])
  const checks = verify(parts, e, print.map(x => x.check))
  const items: Ready[] = parts.map((q, i) => ({ name: q.name, role: q.role, count: q.count, color: q.color, mesh: lay(print[i].mesh, q, flipLid) }))
  // A colored rim or label must keep its place on the body.
  let drop = 0
  items.forEach((item, k) => {
    if (!k || !rides(item.role)) { drop = bounds(print[k].mesh.positions).lo[2]; return }
    const q = new Float32Array(print[k].mesh.positions)
    for (let i = 2; i < q.length; i += 3) q[i] -= drop
    item.mesh = { positions: q, indices: print[k].mesh.indices }
  })
  return { items, checks, ok: checks.every(c => c.ok), step: e.step, volume: parts.reduce((v, p, i) => v + e.parts[i].facts.volume * p.count, 0) }
}

export const slug = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 40) || 'part'

/** One design used in a drawer, and everywhere it goes. */
export interface Used { name: string; parts: Part[]; size: P3; flipLid: boolean; at: number[][]; swap?: number | null; join?: boolean; rim?: { at: number; color: string }; /** The drawer it goes in, when there are several. */ drawer?: string }

export type DrawerKind = '3mf' | 'stl' | 'step'

export async function packDrawer(used: Used[], kind: DrawerKind, say: (t: string) => void): Promise<{ checks: Check[]; ok: boolean; data?: Uint8Array | string }> {
  if (kind === 'step') return assemble(used, say)
  const files: Record<string, Uint8Array> = {}, failed: Check[] = [], rows = [['Quantity', 'Part', 'Width mm', 'Depth mm', 'Height mm', 'Solid volume cm3', 'Label color at mm', 'Rim color at mm', 'Rim color', 'File']]
  const many = used.some(u => u.drawer), folders = [...new Set(used.map(u => u.drawer ?? ''))]
  if (many) rows[0].unshift('Drawer')
  // Drawers often share parts, such as their baseplates. Each is built once.
  const built = new Map<string, Checked>()
  let done = 0
  for (const u of used) {
    say(`Checking ${++done} of ${used.length}: ${u.name}`)
    const own = used.filter(o => o.drawer === u.drawer), folder = many ? `${folders.indexOf(u.drawer ?? '') + 1}-${slug(u.drawer ?? '')}/` : ''
    const key = JSON.stringify([u.parts, u.flipLid]), r = built.get(key) ?? await prepare(u.parts, u.flipLid)
    built.set(key, r)
    const n = u.at.length, name = `${folder}${String(own.indexOf(u) + 1).padStart(2, '0')}-${slug(u.name)}-print-${n}`
    if (!r.ok) { failed.push(...r.checks.filter(c => !c.ok).map(c => ({ ok: false, text: `${u.name}: ${c.text}` }))); continue }
    if (kind === '3mf') files[name + '.3mf'] = threemf(r.items)
    else { const items = u.join ? together(r.items) : r.items; for (const i of items) files[items.length > 1 ? `${name}-${slug(i.name)}${i.count > 1 ? `-x${i.count}` : ''}.stl` : name + '.stl'] = stl(i.mesh) }
    rows.push([...(many ? [u.drawer ?? ''] : []), String(n), u.name, ...u.size.map(v => v.toFixed(1)), (r.volume / 1000).toFixed(1), u.swap?.toFixed(1) ?? '', u.rim?.at.toFixed(1) ?? '', u.rim?.color ?? '', name + (kind === '3mf' ? '.3mf' : '.stl')])
  }
  if (failed.length) return { checks: failed, ok: false }
  files['parts-list.csv'] = strToU8('\ufeff' + rows.map(r => r.map(cell).join(',')).join('\r\n') + '\r\n')
  const copies = used.reduce((n, u) => n + u.at.length, 0)
  return {
    ok: true, data: zipSync(files, { level: kind === '3mf' ? 0 : 6 }),
    checks: [...(many ? [{ ok: true, text: `${folders.length} drawers, each in its own folder` }] : []), { ok: true, text: `${built.size} different designs, ${copies} to print in all` }, { ok: true, text: 'Every design is a valid solid in both engines' }, { ok: true, text: 'Print meshes are closed, with no holes' }, { ok: true, text: 'A parts list is in the folder' }],
  }
}

// Spreadsheets run text that starts like a formula, so mark it as plain text.
const cell = (s: string) => { const t = /^[=+\-@\t\r]/.test(s) && Number.isNaN(Number(s)) ? "'" + s : s; return /[",\r\n]/.test(t) ? `"${t.replace(/"/g, '""')}"` : t }

async function assemble(used: Used[], say: (t: string) => void) {
  say('Building the whole drawer')
  const parts = used.flatMap(u => u.parts)
  const [a, print] = await Promise.all([
    exacter.call<Assembled>('assemble', { groups: used.map(u => ({ name: u.name, parts: u.parts, at: u.at })) }, 600_000),
    mesher.call<Printed[]>('print', { parts }, 300_000),
  ])
  const off = Math.max(...a.parts.map((f, i) => Math.abs(f.volume / print[i].check.volume - 1)))
  const valid = a.parts.every((f, i) => f.valid && (rides(parts[i].role) || f.solids === 1))
  const same = a.back.valid && a.back.solids === a.solids && Math.abs(a.back.volume / a.volume - 1) < 5e-4
  const checks: Check[] = [
    { ok: valid, text: valid ? `${a.solids} valid solids, each in its place` : 'A part is broken or in separate pieces' },
    { ok: off < 0.01, text: off < 0.01 ? `Two engines agree on volume within ${Math.max(off * 100, 0.01).toFixed(2)}%` : 'The two engines disagree on volume, so something is missing' },
    { ok: same, text: 'STEP reads back as the same solids' },
  ]
  return { checks, ok: checks.every(c => c.ok), data: a.step }
}

/** Every printed part that is too big for the printer, and by how much. */
export function tooBig(shown: Shown[], printer: P3, flipLid: boolean, show: (mm: number) => string): string[] {
  const [X, Y, Z] = printer
  const rims = new Map(grouped(shown).map(g => [g[0], g.find(s => s.role === 'rim')]))
  return shown.filter(s => s.role !== 'tool' && !rides(s.role)).flatMap(s => {
    const { lo, hi } = bounds(lay(s.mesh, s, flipLid).positions)
    const rim = rims.get(s)
    if (rim && s.role === 'print') hi[2] = Math.max(hi[2], bounds(rim.mesh.positions).hi[2] - bounds(s.mesh.positions).lo[2])
    const [a, b, c] = [0, 1, 2].map(i => hi[i] - lo[i])
    const over = [[Math.max(a, b) - Math.max(X, Y), 'too long'], [Math.min(a, b) - Math.min(X, Y), 'too wide'], [c - Z, 'too tall']] as const
    const why = over.filter(o => o[0] > 0.01).map(o => `${show(o[0])} ${o[1]}`)
    return why.length ? [`${s.name} is ${why.join(' and ')} for your printer`] : []
  })
}
