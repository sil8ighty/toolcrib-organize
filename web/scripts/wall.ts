// Random holders with a wall back, tool rails and stepped stands: both engines,
// tools clear, and hooks that go into the back and into a cleat, a pegboard, a SKÅDIS board or an
// openGrid wall.
// Usage: node scripts/wall.ts <first seed> <count> [seconds] [quick|full] [kind] [hang]
import type { Exported } from '../src/engine/exact.worker.ts'
import { bounds, lay, rides, verify, weld } from '../src/engine/files.ts'
import type { Boxed, Design, Node, Output } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice, random } from './random.ts'

const [first, count, limit] = [+process.argv[2] || 1, +process.argv[3] || 40, (+process.argv[4] || 45) * 1000], quick = process.argv[5] === 'quick', only = process.argv[6] === 'any' ? '' : process.argv[6], one_hang = process.argv[7]
const { core, mesh, solid } = await engines(!quick), { rack, bin, box } = core.defaults(), { rails, stands } = core.samples(), sets = core.tools()
const bad: string[] = [], refused: Record<string, number> = {}, kinds: Record<string, number> = {}, began = performance.now()
let worst = 0
const prism = (axis: 'x' | 'y', at: number, h: number, p: [number, number][]): Node => ({ op: 'prism', axis, at, h, loops: [{ start: p[0], segs: p.slice(1).map(q => ({ line: q })) }] })
for (let seed = first; seed < first + count && performance.now() - began < limit; seed++) {
  const r = dice(seed + 9e6), num = (lo: number, hi: number) => +(lo + r() * (hi - lo)).toFixed(2), int = (lo: number, hi: number) => lo + Math.floor(r() * (hi - lo + 1)), yes = (p = 0.5) => r() < p, one = <T,>(l: readonly T[]) => l[int(0, l.length - 1)]
  const what = one((['old', 'rail', 'steps', 'slant', 'chest'] as const).filter(k => !only || k === only)), bed: [number, number] = one([[180, 180], [220, 220], [256, 256]])
  const hang = { hang: one((['screws', 'cleat', 'peg', 'skadis', 'opengrid', 'magnets'] as const).filter(k => !one_hang || k === one_hang)), slot_t: one([3, 5]), steel_d: one([6.5, 8.5, 10.5, 20.5]), steel_h: one([2.4, 3.4, 5.4]), cleat_t: one([12, 18, 19, 25]), board_t: one([3.2, 4.8, 6.4]), peg_d: one([4.8, 6.35, 7.14]) }
  const style = { label_style: one(['raised', 'top', 'engraved', 'inlay', 'none'] as const), label_size: num(3, 8), edge: one(['sharp', 'chamfer', 'round'] as const), edge_size: num(0.2, 3), rim_on: yes(0.2), rim_h: num(1, 8) }
  let d: Design | ({ kind: 'box' } & Boxed)
  if (what === 'old') { let k = seed * 7; let v = random(k, bin, rack, sets); while (v.kind === 'wrench') v = random(k += 1e6, bin, rack, sets); d = { ...v, ...hang, ...(v.kind === 'bin' ? {} : { split: yes(0.4), bed }) } as Design }
  else if (what === 'chest') d = { kind: 'box', ...box, shape: 'chest', chest: { ...box.chest, ...hang, nx: int(1, 4), ny: int(1, 4), drawers: int(1, 4), tall: num(14, 60), wall: num(1.6, 4), lip: yes(), texture: { ...box.chest.texture, kind: one(['none', 'ribs', 'hex'] as const) } } }
  else {
    const forms = what === 'rail' ? rails : stands, sizes = Array.from({ length: int(1, 9) }, (_, i) => {
      if (what === 'slant') return { size: `S${i}`, pins: { width: { v: num(4, 45) } }, qty: 1 }
      const f = one(forms), pins: Record<string, { v: number }> = {}
      for (const [k, name] of (what === 'rail' ? ['across', 'deep', 'top_w', 'top_d', 'long'] : ['across', 'deep', 'hole', 'top_w', 'long']).entries()) if (yes(0.3)) pins[name] = { v: +(Math.max(2, f.dims[k]) * num(0.85, 1.2)).toFixed(2) }
      return { size: one(['PH1', '10', '1/4', 'T25', '13']), form: f.id, qty: yes(0.15) ? 2 : 1, pins }
    })
    d = { kind: what, ...rack, ...style, ...hang, ...(what !== 'rail' && yes(0.4) ? { hang: 'none' as const } : {}), base: { ...rack.base, kind: yes(0.4) ? 'grid' : 'flat', magnets: yes(0.2) }, sizes, split: yes(0.5), bed, lines: int(1, 4), step: yes(0.8) ? num(3, 40) : 0, small_first: yes(), fit: num(0.3, 1.5), gap: num(1, 10), seat: num(8, 24), title: yes(0.2) ? 'DESK' : '', width: yes(0.2) ? num(60, 400) : 0, depth: yes(0.2) ? num(40, 200) : 0, label_turn: one(['auto', 'across', 'along'] as const), lean_deg: int(0, 45), fin: num(1.2, 8), fin_h: num(20, 120), fin_d: num(25, 160), notch: yes(0.7) }
  }
  const h = d.kind === 'box' ? d.chest : d, on = h.hang !== 'none', tag = `${seed} ${d.kind} ${h.hang}`
  let o: Output
  try { o = core.build(d as Design) } catch (e) { const m = (e as Error).message; if (/panic|unreachable|memory|type|field/i.test(m)) { bad.push(`${tag}: core ${m}`); break } const k = m.replace(/[\d./-]+/g, 'N'); refused[k] = (refused[k] ?? 0) + 1; continue }
  kinds[`${d.kind} ${h.hang}`] = (kinds[`${d.kind} ${h.hang}`] ?? 0) + 1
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
    const hook = o.parts.findIndex(p => p.name === 'Wall hook')
    if (on && h.hang !== 'screws' && h.hang !== 'magnets') {
      if (hook < 0) bad.push(`${tag}: no hooks`)
      else {
        const at = [[0, 0, 0], ...o.parts[hook].copies] as [number, number, number][], b = bounds(mesh.bare(live[hook]).positions), y0 = Math.max(...prints.slice(0, d.kind === 'box' ? 1 : 99).map(i => bounds(mesh.bare(live[i]).positions).hi[1])), x = b.lo[0]
        // Its shoulder in the slot. The curled tip can be higher. A colored rim is part of the back.
        const top = bounds(mesh.bare(live[hook].intersect(mesh.solid(prism('x', -900, 1800, [[-900, -900], [y0 - 1, -900], [y0 - 1, 900], [-900, 900]])))).positions).hi[2], holds = [...prints, ...o.parts.flatMap((p, i) => p.role === 'rim' ? [i] : [])]
        // It slides up out of its slot, and rests against the roof.
        for (const c of at) for (const i of holds) { const down = live[hook].translate([c[0], c[1], c[2] - 15]); if (mesh.overlap(live[i], down) > 0.01) bad.push(`${tag}: a hook catches in its slot`) }
        for (const c of at) if (!holds.some(i => mesh.overlap(live[i], live[hook].translate([c[0], c[1], c[2] + 0.5])) > 1)) bad.push(`${tag}: nothing rests on a hook`)
        for (const c of at) if (!holds.some(i => mesh.overlap(live[i], live[hook].translate([c[0], c[1] + 0.8, c[2]])) > 1)) bad.push(`${tag}: a hook pulls out of its slot`)
        if (h.hang === 'cleat') {
          const z = top - 12, t = h.cleat_t, strip = mesh.solid(prism('x', -900, 1800, [[y0 + 0.02, z - 60], [y0 + t, z - 60], [y0 + t, z - t - 0.05], [y0 + 0.02, z - 0.07]]))
          for (const c of at) if (mesh.overlap(strip, live[hook].translate(c)) > 0.01) bad.push(`${tag}: a hook runs into the cleat`)
          for (const i of prints) if (mesh.overlap(strip, live[i]) > 0.01) bad.push(`${tag}: ${o.parts[i].name} runs into the cleat`)
          if (b.hi[1] > y0 + t - 0.5) bad.push(`${tag}: a hook reaches the wall`)
          if (mesh.overlap(strip, live[hook].translate([0, 0, -0.5])) < 1) bad.push(`${tag}: a hook does not rest on the cleat`)
        } else if (h.hang === 'skadis') {
          // Slots in every other place of a 20 mm grid. The hook goes in level, then down.
          const px = x + 2.2, rest = top - 8, slots: Node[] = []
          for (let i = -28; i <= 28; i++) for (let k = -5; k <= 2; k++) if ((i + k) % 2 === 0) { const cx = px + i * 20, cz = rest + 7.3 + k * 20; slots.push(prism('y', y0, 30, [[cx - 2.5, cz - 5], [cx + 2.5, cz - 5], [cx + 2.5, cz + 5], [cx - 2.5, cz + 5]]), ...[-5, 5].map((dz): Node => ({ op: 'place', item: { op: 'cone', x: 0, y: 0, z: 0, r1: 2.5, r2: 2.5, h: 30 }, m: [1, 0, 0, cx, 0, 0, 1, y0, 0, -1, 0, cz + dz] }))) }
          const board = mesh.solid({ op: 'cut', base: prism('y', y0 + 3.21, h.slot_t, [[px - 550, rest - 95], [px + 550, rest - 95], [px + 550, rest + 60], [px - 550, rest + 60]]), tools: slots })
          for (const c of at) for (const dy of [0, 2, 4, 6, 8, 10, 14]) { const v = mesh.overlap(board, live[hook].translate([c[0], c[1] - dy, c[2] + (dy ? 7.35 : 0)])); if (v > 0.01) bad.push(`${tag}: a hook jams ${dy} mm out of its slot, ${v.toFixed(2)} mm3`) }
          if (mesh.overlap(board, live[hook].translate([0, -1, 0])) < 1) bad.push(`${tag}: a hook pulls straight out`)
          if (mesh.overlap(board, live[hook].translate([0, 0, -0.6])) < 0.5) bad.push(`${tag}: a hook does not rest in its slot`)
          for (const i of prints) if (mesh.overlap(board, live[i]) > 0.01) bad.push(`${tag}: ${o.parts[i].name} runs into the board`)
        } else if (h.hang === 'opengrid') {
          // Published cell: 28 mm apart, 25.8 across at the face, 25 at the lip and 26.4 in the groove.
          const px = x + 13.6, pz = top - 13, y1 = y0 + 1, cells: Node[] = [], full = seed % 2 === 0
          const eight = (half: number, corner: number) => { const q = corner * Math.SQRT2 - half, p = [[q, -half], [half, -q], [half, q], [q, half], [-q, half], [-half, q], [-half, -q], [-q, -half]] as [number, number][]; return { start: p[0], segs: p.slice(1).map(line => ({ line })) } }
          const front: [number, number, number][] = [[-0.01, 12.91, 15.639], [0.4, 12.5, 15.229], [1.4, 12.5, 14.229], [2.4, 13.2, 14.229]], secs = [...front, ...(full ? front.map(([d, a, b]): [number, number, number] => [6.8 - d, a, b]).reverse() : [[4.01, 13.2, 14.229] as [number, number, number]])]
          for (let i = -14; i <= 14; i++) for (const k of [-2, -1, 0, 1]) cells.push({ op: 'place', item: { op: 'loft', secs: secs.map(([d, a, b]) => [d, eight(a, b)]) } as Node, m: [1, 0, 0, px + i * 28, 0, 0, 1, y1, 0, -1, 0, pz + k * 28] })
          const board = mesh.solid({ op: 'cut', base: prism('y', y1, full ? 6.8 : 4, [[px - 400, pz - 70], [px + 400, pz - 70], [px + 400, pz + 42], [px - 400, pz + 42]]), tools: cells })
          for (const c of at) { const v = mesh.overlap(board, live[hook].translate(c)); if (v > 0.01) bad.push(`${tag}: a snap runs into the board by ${v.toFixed(2)} mm3`) }
          for (const i of prints) if (mesh.overlap(board, live[i]) > 0.01) bad.push(`${tag}: ${o.parts[i].name} runs into the board`)
          if (b.hi[1] > y1 + 3.81) bad.push(`${tag}: a snap reaches the wall`)
          const half = (up: boolean) => live[hook].intersect(mesh.solid(prism('x', -900, 1800, up ? [[-900, pz], [900, pz], [900, 900], [-900, 900]] : [[-900, -900], [900, -900], [900, pz], [-900, pz]])))
          for (const up of [true, false]) if (mesh.overlap(board, half(up).translate([0, -1, -0.09])) < 0.2) bad.push(`${tag}: the ${up ? 'lip' : 'catch'} does not hold`)
          // Everything but the springy catch goes in with its lip first.
          const stiff = live[hook].intersect(mesh.solid(prism('x', -900, 1800, [[-900, pz - 12.24], [900, pz - 12.24], [900, 900], [-900, 900]])))
          for (const a of [0, 1, 2, 3, 4, 6, 8]) { const tip = stiff.translate([0, -y1, -pz - 13.05]).rotate([-a, 0, 0]); let least = 9; for (let dy = -4; dy <= 1 && least > 0.02; dy += 0.25) for (let dz = -1; dz <= 0.3; dz += 0.1) least = Math.min(least, mesh.overlap(board, tip.translate([0, y1 + dy, pz + 13.05 + dz]))); if (least > 0.02 && a < 5) bad.push(`${tag}: a snap jams at ${a} degrees, ${least.toFixed(2)} mm3`) }
        } else {
          // A board with every hole, and the hook swung in from 60 degrees.
          const px = x + 5.4 * h.peg_d / 6.35 / 2, pz = top - (7.5 - h.board_t / 2), holes: Node[] = []
          for (let i = -14; i <= 14; i++) for (let k = -3; k <= 1; k++) holes.push({ op: 'place', item: { op: 'cone', x: 0, y: 0, z: -1, r1: h.peg_d / 2, r2: h.peg_d / 2, h: h.board_t + 2 }, m: [1, 0, 0, px + i * 25.4, 0, 0, 1, y0 + 3.2, 0, -1, 0, pz + k * 25.4] })
          const board = mesh.solid({ op: 'cut', base: prism('y', y0 + 3.21, h.board_t - 0.02, [[px - 340, pz - 90], [px + 340, pz - 90], [px + 340, pz + 30], [px - 340, pz + 30]]), tools: holes })
          for (const c of at) if (mesh.overlap(board, live[hook].translate(c)) > 0.02) bad.push(`${tag}: a hook misses its holes at ${c[0].toFixed(1)}, ${mesh.overlap(board, live[hook].translate(c)).toFixed(2)} mm3`)
          const cy = y0 + 3.2 + h.board_t / 2, cz = pz + 8
          for (const a of [3, 6, 10, 20, 40, 60, 80]) { const tip = live[hook].translate([0, -cy, -cz]).rotate([-a, 0, 0]); const v = Math.min(...[-0.4, -0.2, 0, 0.2].map(z => mesh.overlap(board, tip.translate([0, cy, cz + z])))); if (v > 0.3) bad.push(`${tag}: a hook jams at ${a} degrees, ${v.toFixed(2)} mm3`) }
          if (mesh.overlap(board, live[hook].translate([0, -3, 0])) < 1) bad.push(`${tag}: a hook pulls straight out`)
        }
        const bed2 = bounds(lay(mesh.bare(live[hook]), o.parts[hook], false).positions); if (Math.abs(bed2.hi[2] - (h.hang === 'opengrid' ? 8.8 : 18)) > 0.01) bad.push(`${tag}: a hook is ${bed2.hi[2].toFixed(2)} tall on the bed`)
      }
    }
    if (d.kind !== 'box') {
      const all = bounds(Float32Array.from(o.parts.flatMap((p, i) => i === 0 || (d.kind !== 'bin' && p.role === 'print') || rides(p.role) ? [...mesh.bare(live[i]).positions] : [])))
      for (let i = 0; i < 3; i++) if (Math.abs(all.hi[i] - all.lo[i] - o.size[i]) > 0.25 || i < 2 && Math.abs(all.hi[i] + all.lo[i]) > 0.7) bad.push(`${tag}: axis ${i} is ${all.lo[i].toFixed(2)} to ${all.hi[i].toFixed(2)} but says ${o.size[i].toFixed(2)}`)
      if (d.kind !== 'bin') { const n = d.sizes.reduce((n, s) => n + (stands.find(f => f.id === s.form && d.kind === 'steps')?.dims[4] === 0 ? 0 : Math.max(1, s.qty ?? 1)), 0); if (d.kind !== 'slant' && o.refs.length !== n) bad.push(`${tag}: ${o.refs.length} tools of ${n}`) }
    }
    for (const [i, m] of live.entries()) if (!rides(o.parts[i].role) && m.decompose().length !== 1) bad.push(`${tag}: ${o.parts[i].name} is in ${m.decompose().length} pieces`)
    if (quick) { mesh.clear(); continue }
    const t = performance.now(), shapes = o.parts.map(p => solid.build(p.node)), { text, back } = solid.step(shapes)
    const e: Exported = { step: text, back, parts: shapes.map(s => ({ facts: solid.facts(s) })) }
    worst = Math.max(worst, performance.now() - t)
    const closed = live.map(m => { const q = weld(mesh.bare(m)); return mesh.closed(q.positions, q.indices) })
    for (const c of verify(o.parts, e, closed)) if (!c.ok) bad.push(`${tag}: ${c.text} | ${o.parts.map((p, i) => ({ n: p.name, f: e.parts[i].facts, v: live[i].volume() })).filter(x => !x.f.valid || x.f.solids !== 1 && !/Labels|Rim/.test(x.n) || Math.abs(x.f.volume / x.v - 1) > 0.01).map(x => `${x.n} valid=${x.f.valid} solids=${x.f.solids} ${x.f.volume.toFixed(0)}/${x.v.toFixed(0)}`).join(', ')}`)
  } catch (e) { bad.push(`${tag}: threw ${String((e as Error)?.message ?? e).slice(0, 200)}`) }
  try { mesh.clear(); if (!quick) solid.clear() } catch (e) { bad.push(`${tag}: engine lost, ${e}`); break }
}
console.log(JSON.stringify({ first, kinds, refused, faults: bad.length, slowest: Math.round(worst) }))
for (const b of bad.slice(0, 14)) console.log(b)
