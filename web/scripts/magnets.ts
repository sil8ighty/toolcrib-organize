// Random parts with pockets for magnets: a magnet goes into every pocket, the
// plastic around and over it is whole, and both engines agree.
// Usage: node scripts/magnets.ts <first seed> <count> [seconds] [quick|full] [kind]
import type { Exported } from '../src/engine/exact.worker.ts'
import { rides, verify, weld } from '../src/engine/files.ts'
import type { Boxed, Design, Node, Output } from '../src/engine/types.ts'
import { fromSet } from '../src/state.ts'
import { engines } from './engines.ts'
import { dice, random } from './random.ts'

const [first, count, limit] = [+process.argv[2] || 1, +process.argv[3] || 40, (+process.argv[4] || 45) * 1000], quick = process.argv[5] === 'quick', only = process.argv[6]
const { core, mesh, solid } = await engines(!quick), { rack, bin, box } = core.defaults(), { rails, stands, trays } = core.samples() as unknown as Record<string, { id: string }[]>, sets = core.tools()
const bad: string[] = [], refused: Record<string, number> = {}, kinds: Record<string, number> = {}, began = performance.now()
let pockets = 0, none = 0
type M = number[]
const own = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0], mul = (a: M, b: M) => [0, 1, 2].flatMap(r => [0, 1, 2, 3].map(c => [0, 1, 2].reduce((s, k) => s + a[r * 4 + k] * b[k * 4 + c], c === 3 ? a[r * 4 + 3] : 0)))
/** Every upright cylinder of this size in a recipe, with where it ends up. */
function find(n: unknown, d: number, h: number, m: M, out: M[]) {
  if (!n || typeof n !== 'object') return
  if (Array.isArray(n)) { n.forEach(v => find(v, d, h, m, out)); return }
  const v = n as { op?: string; at?: number[][]; item?: unknown; m?: M; x: number; y: number; z: number; r1: number; r2: number; h: number }
  if (v.op === 'cone' && Math.abs(v.r1 - d / 2) < 1e-6 && Math.abs(v.r2 - d / 2) < 1e-6 && Math.abs(v.h - h - 1) < 1e-6) out.push(mul(m, [1, 0, 0, v.x, 0, 1, 0, v.y, 0, 0, 1, v.z]))
  else if (v.op === 'at') for (const p of v.at!) find(v.item, d, h, mul(m, [1, 0, 0, p[0], 0, 1, 0, p[1], 0, 0, 1, p[2]]), out)
  else if (v.op === 'place') find(v.item, d, h, mul(m, v.m!), out)
  else Object.values(v).forEach(x => find(x, d, h, m, out))
}
for (let seed = first; seed < first + count && performance.now() - began < limit; seed++) {
  const r = dice(seed + 5e6), num = (lo: number, hi: number) => +(lo + r() * (hi - lo)).toFixed(2), int = (lo: number, hi: number) => lo + Math.floor(r() * (hi - lo + 1)), yes = (p = 0.5) => r() < p, one = <T,>(l: readonly T[]) => l[int(0, l.length - 1)]
  const what = one((['old', 'old', 'blocks', 'hand', 'steps', 'slant', 'down', 'canister', 'case', 'tipout', 'chest', 'back'] as const).filter(k => !only || k === only)), [d, h] = one([[6.5, 2.4], [8.5, 3.4], [10.5, 3.4], [4.13, 1.9], [20.3, 5.4]]), glue = { magnets: true, magnet_d: d, magnet_h: h }
  const flat = { ...rack.base, ...glue, kind: 'flat' as const }, bed: [number, number] = one([[120, 120], [180, 180], [256, 256]]), look = { kind: one(['none', 'ribs', 'hex', 'diamond'] as const), size: num(4, 12), depth: num(0.4, 1.5) }
  let v: Design | ({ kind: 'box' } & Boxed)
  if (what === 'old') { const q = random(seed * 11, bin, rack, sets); v = { ...q, hang: 'none', base: { ...q.base, ...glue, kind: 'flat' }, ...(q.kind === 'bin' ? {} : { split: yes(), bed }) } as Design }
  else if (what === 'back') { let k = seed * 11, q = random(k, bin, rack, sets); while (q.kind === 'wrench') q = random(k += 1e6, bin, rack, sets); v = { ...q, hang: 'magnets', steel_d: d, steel_h: h, ...(q.kind === 'bin' ? {} : { split: yes(), bed }) } as Design }
  else if (what === 'canister' || what === 'case' || what === 'tipout' || what === 'chest') {
    const outline = one(['rect', 'round', 'hexagon', 'octagon', 'triangle', 'oval'] as const), texture = { ...box.canister.texture, ...look }
    v = { kind: 'box', ...box, shape: what, canister: { ...box.canister, ...glue, outline, texture, across: num(40, 180), depth: num(40, 180), height: num(35, 120), wall: num(1.2, 5), floor: num(1, 6) },
      case: { ...box.case, ...glue, outline: one(['rect', 'rect', 'hexagon', 'octagon'] as const), texture, width: num(60, 260), depth: num(50, 180), base: num(10, 60), lid: num(5, 40), wall: num(2.4, 5), floor: num(1.2, 5), cols: int(1, 3), rows: int(1, 2) },
      tipout: { ...box.tipout, ...glue, outline: one(['rect', 'rect', 'hexagon', 'round'] as const), texture, width: num(60, 200), depth: num(60, 140), height: num(60, 140), join: yes(), mount: yes(0.4) },
      chest: { ...box.chest, ...glue, feet: false, hang: 'none', texture, nx: int(1, 4), ny: int(1, 4), drawers: int(1, 3), tall: num(14, 50), wall: num(1.6, 4) } }
  } else {
    const kind = what === 'blocks' ? one(['wrench', 'hand'] as const) : what === 'down' ? 'socket' : what
    const list = sets.filter(s => s.kind === kind), full = list.length ? fromSet(one(list), rack) : null, from = full ? int(0, Math.max(0, full.sizes.length - 3)) : 0
    const sizes = what === 'steps' ? Array.from({ length: int(2, 9) }, () => ({ size: '10', form: one(stands).id, qty: 1, pins: {} })) : what === 'slant' ? Array.from({ length: int(2, 7) }, (_, i) => ({ size: `S${i}`, qty: 1, pins: { width: { v: num(4, 45) } } })) : full ? full.sizes.slice(from, from + int(2, 7)) : what === 'hand' || what === 'blocks' ? Array.from({ length: int(2, 6) }, () => ({ size: 'PH2', form: one(trays ?? rails).id, qty: 1, pins: {} })) : [8, 10, 12, 13, 15, 17].slice(0, int(2, 6)).map(n => ({ size: String(n), qty: 1, pins: {} }))
    v = { ...(full ?? rack), kind, base: flat, sizes, hold: what === 'blocks' ? 'blocks' : what === 'down' ? 'down' : 'lay', split: what !== 'blocks' && yes(), bed, lines: int(1, 3), step: num(0, 30), gap: num(1, 8), edge: one(['sharp', 'chamfer', 'round'] as const), edge_size: num(0.2, 3) } as Design
  }
  const tag = `${seed} ${what}${v.kind === 'box' ? '' : ' ' + v.kind} ${d}x${h}`
  let o: Output
  try { o = core.build(v as Design) } catch (e) { const m = (e as Error).message; if (/panic|unreachable|memory|type|field/i.test(m)) { bad.push(`${tag}: core ${m}`); break } const k = m.replace(/[\d./-]+/g, 'N'); refused[k] = (refused[k] ?? 0) + 1; continue }
  try {
    const live = o.parts.map(p => mesh.solid(p.node))
    let here = 0
    o.parts.forEach((p, i) => {
      const at: M[] = []
      find(p.node, d, h, own, at)
      if (p.role !== 'print') return
      here += at.length
      at.forEach((m, k) => {
        // Underneath, a pocket starts 1 mm below the bottom. In a back it ends 1 mm behind it.
        const rear = Math.abs(m[6]) > 0.5, up = rear ? 0 : 1, put = (r: number, z: number, t: number): Node => ({ op: 'place', item: { op: 'cone', x: 0, y: 0, z: z + up, r1: r, r2: r, h: t }, m: m as never })
        const over = (n: Node) => { const probe = mesh.solid(n); return o.parts.reduce((s, q, j) => s + (j === i || q.role === 'rim' ? mesh.overlap(live[j], probe) : 0), 0) }, size = (r: number, t: number) => mesh.solid({ op: 'cone', x: 0, y: 0, z: 0, r1: r, r2: r, h: t }).volume()
        if (over(put(d / 2 - 0.2, 0.05, h - 0.1)) > 0.01) bad.push(`${tag}: something is in pocket ${k} of ${p.name}`)
        const roof = rear ? -0.55 : h + 0.05, full = size(d / 2 + 0.5, 0.5), got = over(put(d / 2 + 0.5, roof, 0.5)); if (got < full * 0.995) bad.push(`${tag}: pocket ${k} of ${p.name} breaks through, ${(got / full * 100).toFixed(0)}% left`)
        const ring = size(d / 2 + 0.9, h - 0.9) - size(d / 2, h - 0.9), wall = over(put(d / 2 + 0.9, rear ? 0.1 : 0.8, h - 0.9)); if (wall < ring * 0.985) bad.push(`${tag}: pocket ${k} of ${p.name} has a thin side, ${(wall / ring * 100).toFixed(0)}% left`)
      })
    })
    pockets += here; const said = o.notes.some(n => /no room .*magnets/i.test(n.text)); if (!here) { none++; if (!said) bad.push(`${tag}: no pockets, and nothing says why`) }
    kinds[what] = (kinds[what] ?? 0) + 1
    for (const [i, m] of live.entries()) if (!rides(o.parts[i].role) && m.decompose().length !== 1) bad.push(`${tag}: ${o.parts[i].name} is in ${m.decompose().length} pieces`)
    const tools = o.refs.map(t => mesh.solid(t.node)); tools.forEach((s, a) => o.parts.forEach((p, i) => { if (p.role === 'print') { const v = mesh.overlap(live[i], s); if (v > 0.05) bad.push(`${tag}: ${o.refs[a].name} overlaps ${p.name} by ${v.toFixed(2)} mm3`) } }))
    if (!quick) {
      const shapes = o.parts.map(p => solid.build(p.node)), { text, back } = solid.step(shapes), e: Exported = { step: text, back, parts: shapes.map(s => ({ facts: solid.facts(s) })) }
      const closed = live.map(m => { const q = weld(mesh.bare(m)); return mesh.closed(q.positions, q.indices) })
      for (const c of verify(o.parts, e, closed)) if (!c.ok) bad.push(`${tag}: ${c.text}`)
    }
  } catch (e) { bad.push(`${tag}: threw ${String((e as Error)?.message ?? e).slice(0, 200)}`) }
  try { mesh.clear(); if (!quick) solid.clear() } catch (e) { bad.push(`${tag}: engine lost, ${e}`); break }
}
console.log(JSON.stringify({ first, kinds, pockets, none, refused, faults: bad.length }))
for (const b of bad.slice(0, 14)) console.log(b)
