// Random shaped, textured and lettered boxes and bins: both engines, the moving
// parts, and neighbors side by side. node scripts/shapes.ts <first seed> <seconds> [kind] [quick]
// With quick the CAD engine is left out, which tries many more.
import type { Manifold } from 'manifold-3d'
import { lay, verify, weld } from '../src/engine/files.ts'
import type { Bin, Boxed, Motion, OutlineKind, Part, Texture } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice } from './random.ts'

const first = +(process.argv[2] ?? 1), limit = +(process.argv[3] ?? 45) * 1000, only = process.argv[4], quick = process.argv[5] === 'quick'
const { core, mesh, solid } = await engines(process.argv[5] !== 'quick'), start = core.defaults(), bad: string[] = [], refused: Record<string, number> = {}, count: Record<string, number> = {}, slow: [number, string][] = [], t0 = performance.now()
const moved = (s: Manifold, m: Motion, by: number): Manifold => { const [x, y, z] = m.at, a = m.turn * by; return s.translate(-x, -y, -z).rotate(m.axis === 'x' ? [a, 0, 0] : [0, 0, a]).translate(x, y, z + m.rise * by) }
for (let seed = first; performance.now() - t0 < limit; seed++) {
  const r = dice(seed + 3e6), num = (a: number, b: number) => +(a + r() * (b - a)).toFixed(2), some = <T,>(l: T[]) => l[Math.floor(r() * l.length)], text = () => some(['', '', 'M4', 'DRILL BITS', '1/4-20 x 3/4', 'Q & A %'])
  const surface = (): Texture => ({ kind: some(core.samples().textures.map(t => t.id)), size: num(3, 15), depth: num(0.2, 1.2) }), texture = surface(), lid_look = r() < 0.5 ? null : surface(), font = some(core.samples().fonts.map(f => f.id))
  const kind = only ?? some(['canister', 'tipout', 'case', 'bin']), outline = some<OutlineKind>(['round', 'oval', 'hexagon', 'octagon', 'rect', ...(kind === 'tipout' ? [] : ['half' as const]), ...(kind === 'canister' ? ['triangle' as const] : [])])
  const box: Boxed = { ...start.box, shape: kind as Boxed['shape'],
    canister: { ...start.box.canister, outline, across: num(40, 180), depth: num(40, 180), corner: num(1, 15), height: num(35, 160), wall: num(1.2, 3), lid: r() < 0.6 ? 0 : num(15, 40), pitch: num(2.5, 5), grip: r() < 0.4, lid_texture: r() < 0.7, lid_look, texture, font, text: text(), text_size: num(4, 20), side: text(), side_size: num(4, 20) },
    tipout: { ...start.box.tipout, outline, width: num(70, 220), depth: num(45, 140), height: num(70, 200), corner: num(1, 15), wall: num(1.2, 3), tip: num(20, 60), cells: 1 + Math.floor(r() * 3), join: r() < 0.5, mount: r() < 0.5, texture, font, text: text(), text_size: num(4, 20) },
    case: { ...start.box.case, outline, width: num(50, 220), depth: num(50, 180), base: num(20, 60), lid: num(10, 40), wall: num(2.4, 5), corner: num(1, 25), cols: 1 + Math.floor(r() * 3), rows: 1 + Math.floor(r() * 3), screw: some([20, 25, 30]), lid_look, texture, font, text: text(), text_size: num(4, 20), side: text(), side_size: num(4, 15) } }
  const open = r() < 0.4, bin: Bin = { ...start.bin, base: { ...start.bin.base, kind: r() < 0.7 ? 'grid' : 'flat' }, nx: 1 + Math.floor(r() * 4), ny: 1 + Math.floor(r() * 4), width: num(40, 200), depth: num(40, 200), units: 3 + Math.floor(r() * 10), wall: num(0.8, 2.6), texture, font, textured: [r() < 0.8, r() < 0.8, r() < 0.8, r() < 0.8], front: text(), sides: [text(), text(), text()], front_size: num(4, 30), lid: some(['none', 'flat', 'stack']), lid_text: text(), lid_text_size: num(4, 30), open_front: open, card: open && r() < 0.5, card_text: 'M4', cutouts: [r() < 0.2, r() < 0.2, r() < 0.2, r() < 0.2], vents: r() < 0.1, labels: ['A1', '3/8'], cols: [1, 1] }
  if (process.env.SHOW) console.log(JSON.stringify(kind === 'bin' ? bin : box[kind as 'case']))
  const say = (t: string) => bad.push(`${seed} ${kind} ${kind === 'bin' ? '' : outline} ${texture.kind}${lid_look ? `/${lid_look.kind}` : ''}: ${t}`)
  try {
    let o; try { o = core.build(kind === 'bin' ? { ...bin, kind: 'bin' } : { ...box, kind: 'box' }) } catch (e) { const m = String((e as Error).message); if (/panic|unreachable/.test(m)) say(m); const k = m.replace(/[\d.]+/g, 'N'); refused[k] = (refused[k] ?? 0) + 1; continue }
    const live = o.parts.map(p => mesh.solid(p.node)), [body, second, third] = live
    const free = (what: string, x: Manifold, y: Manifold) => { const v = mesh.overlap(x, y); if (v > 0.05) say(`${what} overlaps by ${v.toFixed(2)}`) }
    const held = (what: string, x: Manifold, y: Manifold) => { if (mesh.overlap(x, y) < 0.2) say(`${what}: nothing stops it`) }
    if (kind === 'canister') { const m = o.parts[1].motion!; for (const by of [0, 0.03, 0.11, 0.27, 0.5, 0.77, 1]) free(`lid ${by}`, body, moved(second, m, by)); held('lid pulled straight up', body, second.translate(0, 0, 1.5)) }
    if (kind === 'tipout') {
      const m = o.parts[1].motion!; for (let k = 0; k <= 12; k++) free(`bucket ${k}/12 open`, body, moved(second, m, k / 12))
      if (![1, 2, 3].some(d => mesh.overlap(body, moved(second, m, 1 + d / m.turn)) > 0.2)) say('bucket tipped too far: nothing stops it')
      held('bucket pulled without lifting', body, second.translate(0, -2, 0)); held('bucket pushed in', body, second.translate(0, 3, 0))
      for (const [y, z] of [[0, 2], [0, 4], [-3, 4], [-8, 4], [-20, 4], [-60, 4], [-150, 4]]) free(`bucket coming out at ${y}, ${z}`, body, second.translate(0, y, z))
    }
    if (kind === 'case') {
      const lid = o.parts[1].motion!, latch = o.parts[2].motion!, turn = (by: number) => moved(third, latch, by)
      free('closed lid', body, second); free('latch on base', body, third); free('latch on lid', second, third)
      for (const d of [14, 45, 100]) { free(`latch at ${d} on lid`, second, turn(d / latch.turn)); free(`latch at ${d} on base`, body, turn(d / latch.turn)) }
      held('lid opened with the latch on', third, moved(second, lid, 57.3 * 0.9 / 50 / Math.abs(lid.turn)))
      for (const d of [1, 3, 8, 20, 45, 90, 135, 180]) free(`lid at ${d}`, body, moved(second, lid, d / Math.abs(lid.turn)))
    }
    // Neighbors stand clear, also of a bucket on its way out.
    for (const n of o.nest ?? []) for (const s of live) { const q = (n.turn ? s.rotate([0, 0, 180]) : s).translate(...n.at); for (const u of live) free(`neighbor at ${n.at.map(v => v.toFixed(0))}`, u, q); if (kind === 'tipout') { free('bucket lifted out beside a neighbor', second.translate(0, 0, 4), q); free('bucket pulled out beside a neighbor', second.translate(0, -30, 4), q) } }
    if (kind !== 'bin') o.parts.forEach((p: Part, i) => { const { positions: q, indices: t } = lay(weld(mesh.bare(live[i])), p, false); let area = 0
      for (let k = 0; k < t.length; k += 3) { const [a, b, c] = [t[k] * 3, t[k + 1] * 3, t[k + 2] * 3]; if (Math.max(q[a + 2], q[b + 2], q[c + 2]) < 0.01) area += Math.abs((q[b] - q[a]) * (q[c + 1] - q[a + 1]) - (q[c] - q[a]) * (q[b + 1] - q[a + 1])) / 2 }
      if (area < 60) say(`${p.name} has only ${area.toFixed(0)} mm2 on the bed`) })
    // The outside is as big as it says, so stacking and drawers still work.
    const b = mesh.join(body, body).boundingBox(); if (kind === 'bin') for (const k of [0, 1]) if (Math.abs(b.max[k] - b.min[k] - o.size[k]) > 0.01) say(`outside is ${(b.max[k] - b.min[k]).toFixed(3)}, not ${o.size[k]}`)
    count[kind] = (count[kind] ?? 0) + 1
    if (quick) { live.forEach((m, i) => { const p = weld(mesh.bare(m)), c = mesh.closed(p.positions, p.indices); if (!c.ok || m.decompose().length !== 1) say(`${o.parts[i].name} is not one closed piece`) }); mesh.clear(); continue }
    const t1 = performance.now(), shapes = o.parts.map(p => solid.build(p.node)), took = performance.now() - t1, { text: step, back } = solid.step(shapes), closed = live.map(m => weld(mesh.bare(m))).map(p => mesh.closed(p.positions, p.indices)), facts = shapes.map(s => ({ facts: solid.facts(s) }))
    for (const c of verify(o.parts, { step, back, parts: facts }, closed)) if (!c.ok) say(`${c.text} ${o.parts.map((p, i) => `${p.name} ${facts[i].facts.valid} ${facts[i].facts.solids} ${facts[i].facts.volume.toFixed(0)}/${closed[i].volume.toFixed(0)}`).join(', ')}`)
    slow.push([took, `${seed} ${kind} ${outline} ${texture.kind}${lid_look ? `/${lid_look.kind}` : ''}`])
  } catch (e) { say(String(e).slice(0, 200)) }
  mesh.clear(); if (!quick) solid.clear()
}
slow.sort((a, b) => b[0] - a[0])
console.log(`RESULT ${JSON.stringify(count)}, exact solids typical ${Math.round(slow[slow.length >> 1]?.[0] ?? 0)} ms, slowest ${slow.slice(0, 2).map(s => `${Math.round(s[0])} ms (${s[1]})`).join(', ')}, refused ${JSON.stringify(refused)}, ${bad.length} faults`)
for (const b of bad.slice(0, 14)) console.log('FAULT ' + b.slice(0, 330))
