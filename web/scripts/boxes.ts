// Random canisters, tip-out bins, cases and drawer units: both engines, and every way the
// parts must move, hold and come apart. node scripts/boxes.ts <first seed> <seconds> [shape]
import type { Manifold } from 'manifold-3d'
import { lay, verify, weld } from '../src/engine/files.ts'
import type { Boxed, Motion, Part, Shape } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice } from './random.ts'

const first = +(process.argv[2] ?? 1), limit = +(process.argv[3] ?? 40) * 1000, only = process.argv[4] as Shape | undefined
const { core, mesh, solid } = await engines(), fresh = core.defaults().box, bad: string[] = [], refused: Record<string, number> = {}, count = { canister: 0, tipout: 0, case: 0, chest: 0 }, t0 = performance.now()
let slowest = 0, tight = 9
const snaps: number[] = []
/** A part opened by this much of its own travel. */
const moved = (s: Manifold, m: Motion, by: number): Manifold => {
  const [x, y, z] = m.at, a = m.turn * by
  if (m.axis === 'y') return s.translate(0, m.rise * by, 0)
  return s.translate(-x, -y, -z).rotate(m.axis === 'x' ? [a, 0, 0] : [0, 0, a]).translate(x, y, z + m.rise * by)
}
for (let seed = first; performance.now() - t0 < limit; seed++) {
  const r = dice(seed + 9e5), num = (a: number, b: number) => +(a + r() * (b - a)).toFixed(2), some = <T,>(l: T[]) => l[Math.floor(r() * l.length)], text = () => some(['', 'M4', 'DRILL BITS', '1/4-20 x 3/4', 'Q & A'])
  const shape = only ?? some<Shape>(['canister', 'tipout', 'case', 'chest']), b: Boxed = {
    shape, colors: {}, base_h: 0,
    canister: { ...fresh.canister, across: num(30, 250), height: num(30, 250), wall: num(1.2, 4), floor: num(1, 4), lid: r() < 0.6 ? 0 : num(8, 50), pitch: num(2.5, 6), fit: num(0.15, 0.6), gasket: r() < 0.5 ? 0 : num(0.5, 3), grip: r() < 0.7, text: text(), text_size: num(4, 20) },
    tipout: { ...fresh.tipout, width: num(50, 250), depth: num(45, 200), height: num(45, 220), wall: num(1.2, 3), tip: num(15, 60), cells: 1 + Math.floor(r() * 3), join: r() < 0.6, mount: r() < 0.5, text: text(), text_size: num(4, 20) },
    case: { ...fresh.case, width: num(34, 280), depth: num(40, 220), base: num(10, 90), lid: num(5, 50), wall: num(2.4, 5), floor: num(1.2, 3), corner: num(1, 25), cols: 1 + Math.floor(r() * 4), rows: 1 + Math.floor(r() * 3), screw: some([20, 25, 30, 40]), snap: num(0, 0.6), text: text(), text_size: num(4, 20) },
    chest: { ...fresh.chest, nx: 1 + Math.floor(r() * 5), ny: 1 + Math.floor(r() * 5), drawers: 1 + Math.floor(r() * 4), tall: num(12, 70), wall: num(1.6, 4), cols: 1 + Math.floor(r() * 3), rows: 1 + Math.floor(r() * 3), feet: r() < 0.7, magnets: r() < 0.5, lip: r() < 0.7, texture: { ...fresh.chest.texture, kind: some(['none', 'ribs', 'diagonal', 'hex']) as typeof fresh.chest.texture.kind }, labels: [text(), text()], text_size: num(4, 14) },
  }
  const say = (t: string) => bad.push(`${seed} ${shape}: ${t}`)
  try {
    let o; try { o = core.build({ ...b, kind: 'box' }) } catch (e) { const m = String((e as Error).message); if (/panic|unreachable/.test(m)) say(m); const k = m.replace(/[\d.]+/g, 'N'); refused[k] = (refused[k] ?? 0) + 1; continue }
    const t = performance.now(), live = o.parts.map(p => mesh.solid(p.node)), [body, second, third] = live, hit = (x: Manifold, y: Manifold) => mesh.overlap(x, y)
    const free = (what: string, x: Manifold, y: Manifold) => { const v = hit(x, y); if (v > 0.05) say(`${what} overlaps by ${v.toFixed(2)}`) }
    const held = (what: string, x: Manifold, y: Manifold) => { if (hit(x, y) < 0.2) say(`${what}: nothing stops it`) }
    if (shape === 'canister') {
      const m = o.parts[1].motion!
      for (const by of [0, 0.03, 0.11, 0.27, 0.5, 0.77, 1]) free(`lid ${by}`, body, moved(second, m, by))
      held('lid pulled straight up', body, second.translate(0, 0, 1.5))
      held('lid turned the wrong way', body, second.rotate([0, 0, 120]).translate(0, 0, 0))
      const gap = body.minGap(moved(second, m, 0.12), 2); tight = Math.min(tight, gap / b.canister.fit)
      // Round shapes are flat pieces here, up to 0.02 mm off.
      if (gap < b.canister.fit - 0.03) say(`threads are ${gap.toFixed(3)} apart, not ${b.canister.fit}`)
    } else if (shape === 'tipout') {
      const m = o.parts[1].motion!
      for (let k = 0; k <= 12; k++) free(`bucket ${k}/12 open`, body, moved(second, m, k / 12))
      if (![1, 2, 3].some(d => hit(body, moved(second, m, 1 + d / m.turn)) > 0.2)) say(`bucket tipped too far: nothing stops it ${JSON.stringify([b.tipout.depth, b.tipout.height, m.turn])}`)
      held('bucket pulled without lifting', body, second.translate(0, -2, 0)); held('open bucket pulled', body, moved(second, m, 0.9).translate(0, -2, 0)); held('bucket pushed in', body, second.translate(0, 3, 0))
      for (const [y, z] of [[0, 2], [0, 4], [-3, 4], [-8, 4], [-20, 4], [-60, 4], [-150, 4]]) free(`bucket coming out at ${y}, ${z}`, body, second.translate(0, y, z))
      if (b.tipout.join) { const h = o.size[2] - 2.2; free('one stacked on another', body, body.translate(0, 0, h + 0.01)); held('stacked one lifted', body, body.translate(0, 0, h + 1)); held('stacked one pushed sideways', body, body.translate(1, 0, h)) }
    } else if (shape === 'chest') {
      const all = live.slice(1), move = o.parts.slice(1).map(p => p.motion!)
      all.forEach((s, k) => {
        for (const by of [0, 0.1, 0.4, 0.7, 1]) free(`drawer ${k + 1} ${by} open`, body, moved(s, move[k], by))
        for (const [j, other] of all.entries()) if (j > k) free(`drawers ${k + 1} and ${j + 1}`, s, other)
        held(`drawer ${k + 1} pushed in`, body, s.translate(0, 1, 0)); held(`drawer ${k + 1} lifted`, body, s.translate(0, 0, 1.2)); held(`drawer ${k + 1} pushed sideways`, body, s.translate(1, 0, 0))
      })
      if (b.chest.lip) {
        const d = core.defaults().bin, { nx, ny } = b.chest, on = mesh.solid(core.build({ kind: 'bin', ...d, nx, ny }).parts[0].node), h = o.size[2] - 4.4
        free('bin stacked on top', body, on.translate(0, 0, h + 0.01)); held('stacked bin pushed sideways', body, on.translate(1.5, 0, h))
      }
    } else {
      const lid = o.parts[1].motion!, l = o.parts[2], latch = l.motion!, each = [third, ...l.copies.map(c => third.translate(c))], turn = (by: number) => moved(third, latch, by)
      free('closed lid', body, second)
      each.forEach((x, k) => { free(`latch ${k} on base`, body, x); free(`latch ${k} on lid`, second, x) })
      const peak = Math.max(...[1, 2, 3, 4, 5, 6, 8, 10].map(d => hit(second, turn(d / latch.turn)))); snaps.push(peak)
      if (b.case.snap > 0.15 && peak < 0.05) say('latch does not snap')
      for (const d of [14, 25, 45, 70, 100]) { free(`latch at ${d} on lid`, second, turn(d / latch.turn)); free(`latch at ${d} on base`, body, turn(d / latch.turn)) }
      held('lid opened with the latch on', third, moved(second, lid, 57.3 * 0.9 / b.case.depth / Math.abs(lid.turn)))
      for (const d of [1, 3, 8, 20, 45, 90, 135, 180]) free(`lid at ${d}`, body, moved(second, lid, d / Math.abs(lid.turn)))
      free('open lid and open latch', turn(1), moved(second, lid, 1))
      held('lid pushed sideways', body, second.translate(0, -0.8, 0))
    }
    // What lies on the bed must have some area to stick with.
    o.parts.forEach((p: Part, i) => { const { positions: q, indices: t } = lay(weld(mesh.bare(live[i])), p, false); let area = 0
      for (let k = 0; k < t.length; k += 3) { const [a, b, c] = [t[k] * 3, t[k + 1] * 3, t[k + 2] * 3]; if (Math.max(q[a + 2], q[b + 2], q[c + 2]) < 0.01) area += Math.abs((q[b] - q[a]) * (q[c + 1] - q[a + 1]) - (q[c] - q[a]) * (q[b + 1] - q[a + 1])) / 2 }
      if (area < 60) say(`${p.name} has only ${area.toFixed(0)} mm2 on the bed`) })
    const shapes = o.parts.map(p => solid.build(p.node)), { text: step, back } = solid.step(shapes), plain = live.map(m => weld(mesh.bare(m))), closed = plain.map(p => mesh.closed(p.positions, p.indices)), facts = shapes.map(s => ({ facts: solid.facts(s) }))
    for (const c of verify(o.parts, { step, back, parts: facts }, closed)) if (!c.ok) say(`${c.text} ${o.parts.map((p, i) => `${p.name} ${facts[i].facts.valid} ${facts[i].facts.solids} ${facts[i].facts.volume.toFixed(0)}/${closed[i].volume.toFixed(0)}`).join(', ')}`)
    slowest = Math.max(slowest, performance.now() - t); count[shape]++
  } catch (e) { say(String(e).slice(0, 200)) }
  mesh.clear(); solid.clear()
}
console.log(`RESULT ${JSON.stringify(count)}, slowest ${Math.round(slowest)} ms, thread gap at least ${(tight * 100).toFixed(0)}% of asked, snap ${snaps.length ? Math.min(...snaps).toFixed(2) + ' to ' + Math.max(...snaps).toFixed(2) : '-'} mm3, refused ${JSON.stringify(refused)}, ${bad.length} faults`)
for (const b of bad.slice(0, 14)) console.log('FAULT ' + b)
