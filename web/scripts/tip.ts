// Pushes the front end of every cutter down in its lane and checks that it
// clears the tray all the way. Usage: node scripts/tip.ts
import { engines } from './engines.ts'
import { fromSet } from '../src/state.ts'
const { core, mesh } = await engines(), { rack } = core.defaults(), DIP = 4
let n = 0, worst = 0; const lifts: number[] = []
for (const s of core.tools().filter(s => s.kind === 'cutter')) for (const hold of ['lay', 'case'] as const) for (const [sunk, edge, edge_size] of [[0.25, 'round', 2.5], [0.4, 'chamfer', 1], [0.45, 'round', 1], [0.7, 'chamfer', 1]] as const) {
  const r = { ...fromSet(s, rack), hold, sunk, edge, edge_size, label_style: 'none' as const }, o = core.build({ kind: 'cutter', ...r }), body = mesh.solid(o.parts[0].node)
  const of = (i: number, k: string) => o.rows[i].dims[k].v, all = o.rows.map((_, i) => i)
  const long = (i: number) => hold === 'case' ? of(i, 'case_l') : of(i, 'length'), thick = (i: number) => hold === 'case' ? of(i, 'case_h') : Math.max(o.rows[i].nominal, of(i, 'shank'))
  const deep = (i: number) => Math.max(thick(i) * sunk, 0.8), L = all.map(long), most = Math.max(...all.map(deep))
  const press = Math.max(3, Math.min(Math.min(26, Math.max(12, Math.max(...L) * 0.3)), Math.min(...L) * 0.42))
  for (const ref of o.refs) {
    const t = mesh.solid(ref.node), b = t.boundingBox(), y = b.min[1] + press, z = o.size[2] - 3 - deep(ref.row) + 0.05, full = Math.atan2(most - deep(ref.row) + DIP - 0.05, press) * 180 / Math.PI
    for (const f of [0, 0.5, 0.98]) { const v = mesh.overlap(body, t.translate([0, -y, -z]).rotate([full * f, 0, 0]).translate([0, y, z])); if (v > worst) worst = v; if (v > 0.5) console.log(s.id, hold, sunk, ref.name, f, 'hits by', v.toFixed(2)) }
    lifts.push(Math.sin(full * Math.PI / 180) * (long(ref.row) - press)); n++
  }
  mesh.clear()
}
lifts.sort((a, b) => a - b)
console.log(`${n} cutters tipped, worst overlap ${worst.toFixed(3)} mm3, far end lifts ${lifts[0].toFixed(1)} to ${lifts.at(-1)!.toFixed(1)} mm`)
