// Bins whose dividers stop short of a plain rim, with corners close to every
// other radius there, built in both engines. node scripts/lowered.ts <first seed> <seconds>
// The first three are bins the CAD engine once got wrong.
import type { Bin } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice, random } from './random.ts'

const first = +(process.argv[2] ?? 1), limit = +(process.argv[3] ?? 40) * 1000, { core, mesh, solid } = await engines(), { bin, rack } = core.defaults(), sets = core.tools(), bad: string[] = [], t0 = performance.now()
const real = random(74009, bin, rack, sets) as Bin, grid = { ...real.base, kind: 'grid' as const, over: [0, 0, 0, 0] as [number, number, number, number] }, sides = [false, true, true, true] as Bin['cutouts']
const known: Bin[] = [real,
  { ...real, wall: 1.6, corner: 2.25, edge_size: 1, divider_drop: 15, rim_on: false, fillet: 0, cols: [1, 2], merge: [], cutouts: sides, lid: 'none', tab: 'full', height: 30 },
  { ...real, base: grid, wall: 1.2, corner: 2.95, edge: 'chamfer', edge_size: 0.5, open_front: false, divider_drop: 15, fillet: 1, cols: [1, 1], merge: [], cutouts: sides, lid: 'none', tab: 'full', height: 50 }]
let done = 0, refused = 0
for (let seed = first - known.length; performance.now() - t0 < limit; seed++) {
  const r = dice(seed + 7e6), num = (a: number, b: number) => +(a + r() * (b - a)).toFixed(3), some = <T,>(l: T[]) => l[Math.floor(r() * l.length)], yes = (p: number) => r() < p
  const wall = some([0.8, 0.85, 0.9, 1, 1.2, 1.6, 2, num(0.8, 2.6)]), corner = yes(0.7) ? +(3.75 - wall + some([-0.1, -0.02, -0.005, 0, 0.001, 0.005, 0.01, 0.02, 0.04, 0.1, 0.2, 0.4])).toFixed(3) : num(0.5, 3.75)
  const b: Bin = known[seed - first + known.length] ?? { ...real, front: '', base: yes(0.5) ? grid : { ...real.base, kind: 'flat' }, wall, corner, edge: some(['round', 'chamfer', 'sharp']), edge_size: num(0.3, 3), lip: yes(0.15) ? 'stack' : 'none', open_front: yes(0.4), scoop: yes(0.6), scoop_flush: yes(0.5), scoop_r: 0, divider_drop: num(1, 15), divider: num(0.8, 3), rim_on: yes(0.3), rim_h: num(1, 8), fillet: num(0, 3), cols: some([[1], [1, 1], [1, 2], [1, 1, 1]]), rows: some([[1], [1, 1]]), merge: [], cutouts: yes(0.5) ? sides : [false, false, false, false], lid: 'none', tab: some(['none', 'full', 'left']), nx: some([1, 1.5, 2]), height: num(25, 80) }
  const say = (t: string) => bad.push(`${seed < first ? 'known ' + (seed - first + known.length + 1) : seed}: ${t}`)
  try {
    let o; try { o = core.build({ ...b, kind: 'bin' }) } catch (e) { if (/panic|unreachable/.test(String(e)) || seed < first) say(String(e)); refused++; continue }
    for (const p of o.parts) {
      const f = solid.facts(solid.build(p.node)), m = mesh.solid(p.node), v = m.volume(), loose = p.role === 'rim' || p.role === 'label'
      if (!f.valid || (!loose && f.solids !== 1) || Math.abs(f.volume / v - 1) > 0.01) say(`${p.name}: valid ${f.valid}, ${f.solids} solids, ${f.volume.toFixed(1)} against ${v.toFixed(1)} mm3, wall ${b.wall}, corner ${b.corner}, ${b.edge}`)
      if (!loose && m.decompose().length !== 1) say(`${p.name}: the print mesh is in pieces`)
    }
    done++
  } catch (e) { say(String(e).slice(0, 160)) }
  mesh.clear(); solid.clear()
}
console.log(`${done} bins, ${refused} refused, ${bad.length} faults`); for (const b of bad.slice(0, 12)) console.log('  ' + b)
process.exit(bad.length ? 1 : 0)
