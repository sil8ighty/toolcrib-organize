// Random trays with round cups, hand tool trays and blocks, and slanted racks:
// both engines, no tool touching its tray or another, and every piece on the bed.
// Usage: node scripts/trays.ts <first seed> <count> [seconds] [quick] [kind]
// quick leaves out the exact solids.
import type { Exported } from '../src/engine/exact.worker.ts'
import { bounds, rides, verify, weld } from '../src/engine/files.ts'
import type { Design, Texture } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice } from './random.ts'

const [first, count, limit] = [+process.argv[2] || 1, +process.argv[3] || 40, (+process.argv[4] || 45) * 1000], quick = process.argv[5] === 'quick', only = process.argv[6]
const { core, mesh, solid } = await engines(), { rack, bin } = core.defaults(), { forms } = core.samples()
const bad: string[] = [], refused: Record<string, number> = {}, kinds: Record<string, number> = {}, began = performance.now()
let worst = 0
for (let seed = first; seed < first + count && performance.now() - began < limit; seed++) {
  const r = dice(seed + 4e6), num = (lo: number, hi: number) => +(lo + r() * (hi - lo)).toFixed(2), int = (lo: number, hi: number) => lo + Math.floor(r() * (hi - lo + 1)), yes = (p = 0.5) => r() < p, one = <T,>(l: readonly T[]) => l[int(0, l.length - 1)]
  const what = one((['cups', 'lay', 'blocks', 'slant'] as const).filter(k => !only || k === only)), feet = yes() ? 'grid' as const : 'flat' as const, bed: [number, number] = one([[180, 180], [220, 220], [256, 256]])
  const style = { label_style: one(['raised', 'top', 'engraved', 'inlay', 'none'] as const), label_size: num(3, 8), edge: one(['sharp', 'chamfer', 'round'] as const), edge_size: num(0.2, 2), rim_on: yes(0.2), rim_h: num(1, 8) }
  let d: Design
  if (what === 'cups') {
    const cols = Array.from({ length: int(1, 6) }, () => one([1, 1, 1.5, 2])), rows = Array.from({ length: int(1, 5) }, () => one([1, 1, 1.5])), merge: [number, number, number, number][] = []
    if (yes(0.6)) { const [a, b, c, e] = [int(0, cols.length - 1), int(0, rows.length - 1), int(0, cols.length - 1), int(0, rows.length - 1)]; merge.push([Math.min(a, c), Math.min(b, e), Math.max(a, c), Math.max(b, e)]) }
    const texture: Texture = { ...bin.texture, kind: one(['none', 'ribs', 'diagonal'] as const) }
    d = { kind: 'bin', ...bin, ...style, label_style: bin.label_style, cups: true, base: { ...bin.base, kind: feet, magnets: yes(0.4), light: yes(0.2) }, nx: int(1, 5), ny: int(1, 4), width: num(40, 200), depth: num(40, 200), units: int(3, 9), cols, rows, merge, divider: num(0.8, 4), divider_drop: yes(0.2) ? num(0, 5) : 0, lip: yes(0.6) ? 'stack' : 'none', texture, labels: Array.from({ length: cols.length * rows.length }, (_, i) => String(i + int(1, 40))), floor: num(0.8, 3), wall: num(0.8, 2.6) }
  } else {
    const names = ['PH1', 'PH2', '1/4 Hex', 'Stubby', '3/8 Swivel', 'T25', '10']
    const sizes = Array.from({ length: int(1, 9) }, () => {
      const f = one(what === 'blocks' ? forms.filter(f => f.dims[0] - f.dims[2] - f.dims[5] > 60) : forms), pins: Record<string, { v: number }> = what === 'slant' ? yes(0.8) ? { width: { v: num(4, 45) } } : {} : {}
      if (what !== 'slant') for (const [i, k] of ['length', 'handle_d', 'handle_l', 'shaft_d'].entries()) if (yes(0.4)) pins[k] = { v: +(f.dims[i] * num(0.8, 1.2)).toFixed(2) }
      return { size: one(names), form: f.id, qty: yes(0.15) ? 2 : 1, pins }
    })
    d = { kind: what === 'slant' ? 'slant' : 'hand', ...rack, ...style, hold: what === 'blocks' ? 'blocks' : 'lay', base: { ...rack.base, kind: feet, magnets: yes(0.3) }, sizes, split: yes(0.6), bed, lines: yes(0.7) ? 1 : int(2, 3), small_first: yes(0.7), each: int(0, 3), nest: yes(0.7), trough: yes(0.7), fit: num(0.3, 1.5), gap: num(1, 8), sunk: num(0.3, 0.95), title: yes(0.2) ? 'DRIVERS' : '', width: yes(0.2) ? num(100, 400) : 0, label_turn: one(['auto', 'across', 'along'] as const), label_back: yes(0.3), lean_deg: int(0, 45), fin: num(1.2, 8), fin_h: num(20, 120), fin_d: num(25, 160), notch: yes(0.7) }
  }
  const tag = `${seed} ${what} ${feet}`
  let o
  try { o = core.build(d) } catch (e) { const m = (e as Error).message; if (/panic|unreachable|memory/i.test(m)) { bad.push(`${tag}: core ${m}`); break } const k = m.replace(/[\d./-]+/g, 'N').replace(/of .*? is/, 'of X is').replace(/^.*? is too thick/, 'X is too thick').replace(/^.*? are too thick/, 'X and Y are too thick'); refused[k] = (refused[k] ?? 0) + 1; continue }
  kinds[what] = (kinds[what] ?? 0) + 1
  try {
    const live = o.parts.map(p => mesh.solid(p.node)), prints = o.parts.flatMap((p, i) => p.role === 'print' ? [i] : [])
    const tools = o.refs.map(t => mesh.solid(t.node))
    tools.forEach((s, a) => {
      for (const i of prints) { const v = mesh.overlap(live[i], s); if (v > 0.05) bad.push(`${tag}: ${o.refs[a].name} overlaps ${o.parts[i].name} by ${v.toFixed(2)} mm3`) }
      for (let b = a + 1; b < tools.length; b++) { const v = mesh.overlap(s, tools[b]); if (v > 0.05) bad.push(`${tag}: ${o.refs[a].name} overlaps ${o.refs[b].name} by ${v.toFixed(2)} mm3`) }
    })
    const loose = o.parts.flatMap((p, i) => p.role === 'part' ? [[0, 0, 0], ...p.copies].map(c => live[i].translate(c as [number, number, number])) : [])
    const solids = [...prints.map(i => live[i]), ...loose]
    for (let a = 0; a < solids.length; a++) for (let b = a + 1; b < solids.length; b++) { const v = mesh.overlap(solids[a], solids[b]); if (v > 0.01) bad.push(`${tag}: printed parts ${a} and ${b} overlap by ${v.toFixed(2)} mm3`) }
    if (what === 'lay' || what === 'blocks') { const n = d.kind === 'bin' ? 0 : d.sizes.reduce((n, s) => n + (s.qty ?? 1), 0); if (o.refs.length !== n) bad.push(`${tag}: ${o.refs.length} tools of ${n}`) }
    const all = bounds(Float32Array.from(o.parts.flatMap((p, i) => p.role === 'print' || rides(p.role) ? [...mesh.bare(live[i]).positions] : [])))
    for (let i = 0; i < 3; i++) if (Math.abs(all.hi[i] - all.lo[i] - o.size[i]) > 0.25) bad.push(`${tag}: axis ${i} is ${(all.hi[i] - all.lo[i]).toFixed(2)} but says ${o.size[i].toFixed(2)}`)
    if (quick) { for (const [i, m] of live.entries()) if (o.parts[i].role === 'print' && m.decompose().length !== 1) bad.push(`${tag}: ${o.parts[i].name} is in ${m.decompose().length} pieces`); mesh.clear(); continue }
    const t = performance.now(), shapes = o.parts.map(p => solid.build(p.node)), { text, back } = solid.step(shapes)
    const e: Exported = { step: text, back, parts: shapes.map(s => ({ facts: solid.facts(s) })) }
    worst = Math.max(worst, performance.now() - t)
    const closed = live.map(m => { const q = weld(mesh.bare(m)); return mesh.closed(q.positions, q.indices) })
    for (const c of verify(o.parts, e, closed)) if (!c.ok) bad.push(`${tag}: ${c.text} | ${o.parts.map((p, i) => ({ n: p.name, f: e.parts[i].facts, v: live[i].volume() })).filter(x => !x.f.valid || x.f.solids !== 1 && !/Labels|Rim/.test(x.n) || Math.abs(x.f.volume / x.v - 1) > 0.01).map(x => `${x.n} valid=${x.f.valid} solids=${x.f.solids} ${x.f.volume.toFixed(0)}/${x.v.toFixed(0)}`).join(', ')}`)
  } catch (e) { bad.push(`${tag}: threw ${String((e as Error)?.message ?? e).slice(0, 200)}`) }
  try { mesh.clear(); solid.clear() } catch (e) { bad.push(`${tag}: engine lost, ${e}`); break }
}
console.log(JSON.stringify({ first, kinds, refused, faults: bad.length, slowest: Math.round(worst) }))
for (const b of bad.slice(0, 12)) console.log(b)
