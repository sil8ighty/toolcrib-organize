// Builds baseplates in both engines and seats real bins on them.
import type { Bin, Drawer, Part } from '../src/engine/types.ts'
import { engines } from './engines.ts'
const { core, mesh, solid } = await engines(), { bin, drawer } = core.defaults()
const cases: Record<string, Partial<Drawer>> = {
  open: {}, floor: { style: 'floor', screws: true }, magnets: { style: 'magnets' }, 'magnets and screws, half cells, round corners': { style: 'magnets', screws: true, half: true, corner: 12 },
  'left, not filled': { align_x: 'left', align_y: 'back', fill: false }, 'tiny': { width: 60, depth: 50 }, 'pitch 50': { pitch: 50, style: 'magnets' },
}
for (const [name, c] of Object.entries(cases)) {
  const d = { ...drawer, ...c }, t0 = performance.now(), { pieces, notes } = core.plates(d, [256, 256]), t1 = performance.now()
  console.log(`${name}: ${pieces.length} kinds, ${pieces.reduce((n, p) => n + p.at.length, 0)} pieces, core ${(t1 - t0).toFixed(1)} ms`, notes.map(n => n.text).join(' | '))
  for (const p of pieces) {
    const t = performance.now(), m = mesh.solid(p.parts[0].node), v = m.volume(), b = m.boundingBox(), a = performance.now() - t
    const u = performance.now(), s = solid.build(p.parts[0].node), f = solid.facts(s), e = performance.now() - u
    const c = mesh.closed(...(({ positions, indices }) => [positions, indices] as const)(mesh.bare(m)))
    console.log(`   ${p.size.map(x => x.toFixed(1)).join(' x ')}: preview ${a.toFixed(0)} ms, exact ${e.toFixed(0)} ms, valid ${f.valid}, solids ${f.solids}/${m.decompose().length}, ${(f.volume / 1000).toFixed(1)} cm3, differs ${((v / f.volume - 1) * 100).toFixed(3)}%, closed ${c.ok}, box ${b.max.map((x: number, i: number) => (x - b.min[i]).toFixed(2)).join(' x ')}`)
  }
  mesh.clear(); solid.clear()
}
// Seat a 2 x 2 bin, and a half-foot bin on a half step, on one plate.
for (const style of ['open', 'magnets'] as const) {
  const d: Drawer = { ...drawer, width: 170, depth: 128, style }, plan = core.plan(d, []), piece = core.plates(d, [256, 256]).pieces[0]
  const plate = mesh.solid(piece.parts[0].node).translate(d.width / 2, d.depth / 2, 0)
  const put = (b: Bin, i: number, j: number) => { const p: Part = core.build({ kind: 'bin', ...b }).parts[0]; return mesh.solid(p.node).translate(plan.origin[0] + (i + b.nx / 2) * 42, plan.origin[1] + (j + b.ny / 2) * 42, plan.floor) }
  const full = put({ ...bin, nx: 2, ny: 2 }, 0, 0), half = put({ ...bin, nx: 1.5, ny: 1, base: { ...bin.base, half: true } }, 0.5, 1), low = (s: typeof full, z: number) => mesh.overlap(plate, s.translate(0, 0, z))
  console.log(`${style}: seated overlap ${low(full, 0).toFixed(4)} and ${low(half, 0).toFixed(4)} mm3; pushed 0.3 mm sideways ${low(full.translate(0.3, 0, 0), 0).toFixed(3)}, 0.5 mm ${low(full.translate(0.5, 0, 0), 0).toFixed(1)}`)
}
