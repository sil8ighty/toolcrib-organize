// Builds random holders in pieces, wrenches in blocks and sockets lying down,
// and checks that every piece fits the printer, clears its neighbours and links.
// Usage: node scripts/holders.ts <first seed> <count> [seconds]
import { bounds, rides, verify, weld } from '../src/engine/files.ts'
import type { Exported } from '../src/engine/exact.worker.ts'
import { fromSet } from '../src/state.ts'
import { engines } from './engines.ts'
import { dice } from './random.ts'

const [first, count, limit] = [+process.argv[2] || 1, +process.argv[3] || 40, (+process.argv[4] || 45) * 1000]
const { core, mesh, solid } = await engines(), { rack } = core.defaults(), sets = core.tools()
const bad: string[] = [], refused: Record<string, number> = {}, kinds: Record<string, number> = {}, began = performance.now()
let done = 0, pieces = 0, worst = 0
for (let seed = first; seed < first + count && performance.now() - began < limit; seed++) {
  const r = dice(seed), num = (lo: number, hi: number) => +(lo + r() * (hi - lo)).toFixed(2), int = (lo: number, hi: number) => lo + Math.floor(r() * (hi - lo + 1)), yes = (p = 0.5) => r() < p, one = <T,>(l: readonly T[]) => l[int(0, l.length - 1)]
  const kind = one(['socket', 'socket', 'wrench', 'wrench', 'collet'] as const), full = fromSet(one(sets.filter(s => s.kind === kind)), rack), bed: [number, number] = one([[120, 120], [180, 180], [220, 220], [256, 256], [250, 210]])
  const hold = kind === 'socket' ? one(['lay', 'down', 'down'] as const) : kind === 'wrench' ? one(['lay', 'blocks'] as const) : 'lay'
  const d = {
    kind, ...full, sizes: full.sizes.filter(() => yes(0.85)), base: { ...rack.base, kind: yes() ? 'grid' as const : 'flat' as const, half: yes(0.2), magnets: yes(0.3) }, hold, split: yes(0.8), bed, each: int(0, 3), lines: yes(0.7) ? 1 : int(2, 3), small_first: yes(0.7),
    fit: num(0.2, 1.2), gap: num(1.5, 8), seat: num(6, 25), step: hold === 'lay' && yes(0.2) ? num(2, 15) : 0, hex: yes() ? 'up' as const : 'down' as const, sunk: num(0.3, 0.8), hold_magnet: yes(0.2), drain: yes(0.2), title: yes(0.2) ? '3/8 DRIVE' : '', width: yes(0.2) ? num(150, 700) : 0, depth: yes(0.1) ? num(60, 200) : 0,
    label_style: one(['raised', 'top', 'engraved', 'inlay', 'none'] as const), label_size: num(3, 7), label_turn: one(['auto', 'auto', 'across', 'along'] as const), label_back: yes(0.3), edge: one(['sharp', 'chamfer', 'round'] as const), edge_size: num(0.2, 2.5),
    lean: kind === 'wrench' && yes(0.3) ? one(['all', 'long'] as const) : 'none' as const, lean_deg: int(5, 50), rim_on: yes(0.25), rim_h: num(1, 8),
  }
  if (!d.sizes.length) continue
  const tag = `${seed} ${kind} ${hold} ${d.base.kind}`
  let o
  try { o = core.build(d) } catch (e) { const m = (e as Error).message; if (/panic|unreachable|memory/i.test(m)) { bad.push(`${tag}: core ${m}`); break } const k = m.replace(/[\d./-]+/g, 'N'); refused[k] = (refused[k] ?? 0) + 1; continue }
  done++; kinds[`${kind} ${hold}`] = (kinds[`${kind} ${hold}`] ?? 0) + 1
  try {
    const live = o.parts.map(p => mesh.solid(p.node)), bodies = o.parts.flatMap((p, i) => p.role === 'print' || p.role === 'rim' ? [i] : []), prints = o.parts.filter(p => p.role === 'print')
    pieces += prints.length
    for (const t of o.refs) { const s = mesh.solid(t.node); for (const i of bodies) { const v = mesh.overlap(live[i], s); if (v > 0.05) bad.push(`${tag}: ${t.name} overlaps ${o.parts[i].name} by ${v.toFixed(2)} mm3`) } }
    // No two printed parts may share any space, links and all.
    const loose = o.parts.flatMap((p, i) => p.role === 'part' ? [[0, 0, 0], ...p.copies].map(c => live[i].translate(c as [number, number, number])) : [])
    const solids = [...o.parts.flatMap((p, i) => p.role === 'print' ? [live[i]] : []), ...loose]
    for (let a = 0; a < solids.length; a++) for (let b = a + 1; b < solids.length; b++) { const v = mesh.overlap(solids[a], solids[b]); if (v > 0.01) bad.push(`${tag}: printed parts ${a} and ${b} overlap by ${v.toFixed(2)} mm3`) }
    if (loose.length) { const [a, b] = solids, gap = b && prints.length > 1 ? loose[0].minGap(a, 2) : 0; if (gap > 0.4) bad.push(`${tag}: a link is ${gap.toFixed(2)} mm from its piece`) }
    if (d.base.kind === 'flat' && prints.length > 1 && !loose.length && d.lines === 1) bad.push(`${tag}: no links`)
    if (o.refs.length !== d.sizes.length) bad.push(`${tag}: ${o.refs.length} tools of ${d.sizes.length}`)
    // Each piece fits, unless even one tool or its depth is too much.
    if (d.split && hold !== 'blocks') for (const p of prints) { const { lo, hi } = bounds(Float32Array.from(mesh.bare(live[o.parts.indexOf(p)]).positions)), [w, y] = [hi[0] - lo[0], hi[1] - lo[1]], [s, l] = [Math.min(...bed), Math.max(...bed)]
      if (y <= s && w > l + 0.01 || y > s && y <= l && w > s + 0.01 && w > 60) bad.push(`${tag}: ${p.name} is ${w.toFixed(1)} x ${y.toFixed(1)} on a ${bed} bed`) }
    const all = bounds(Float32Array.from(o.parts.flatMap((p, i) => p.role === 'print' || rides(p.role) ? [...mesh.bare(live[i]).positions] : [])))
    for (let i = 0; i < 3; i++) if (Math.abs(all.hi[i] - all.lo[i] - o.size[i]) > 0.25) bad.push(`${tag}: axis ${i} is ${(all.hi[i] - all.lo[i]).toFixed(2)} but says ${o.size[i].toFixed(2)}`)
    const t = performance.now(), shapes = o.parts.map(p => solid.build(p.node)), { text, back } = solid.step(shapes)
    const e: Exported = { step: text, back, parts: shapes.map(s => ({ facts: solid.facts(s) })) }
    worst = Math.max(worst, performance.now() - t)
    const closed = live.map(m => { const q = weld(mesh.bare(m)); return mesh.closed(q.positions, q.indices) })
    for (const c of verify(o.parts, e, closed)) if (!c.ok) bad.push(`${tag}: ${c.text} | ${o.parts.map((p, i) => ({ n: p.name, f: e.parts[i].facts, v: live[i].volume() })).filter(x => !x.f.valid || x.f.solids !== 1 && !/Labels|Rim/.test(x.n) || Math.abs(x.f.volume / x.v - 1) > 0.01).map(x => `${x.n} valid=${x.f.valid} solids=${x.f.solids} ${x.f.volume.toFixed(1)}/${x.v.toFixed(1)}`).slice(0, 3).join('; ')}`)
  } catch (e) { bad.push(`${tag}: threw ${String((e as Error)?.message ?? e).slice(0, 200)}`) }
  try { mesh.clear(); solid.clear() } catch (e) { bad.push(`${tag}: engine lost, ${e}`); break }
}
console.log(JSON.stringify({ first, done, pieces, kinds, refused, faults: bad.length, slowest: Math.round(worst) }))
for (const b of bad.slice(0, 12)) console.log(b)
