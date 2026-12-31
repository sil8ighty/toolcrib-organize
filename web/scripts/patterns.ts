// Every pattern on every type of box and on bins, in both engines.
// node scripts/patterns.ts <which share, from 0> <how many shares>
import type { Design, OutlineKind, Shape, Texture } from '../src/engine/types.ts'
import { engines } from './engines.ts'

const share = +(process.argv[2] ?? 0), shares = +(process.argv[3] ?? 1)
const { core, mesh, solid } = await engines(), d = core.defaults(), bad: string[] = [], slow: [number, string][] = []
const types: [Shape | 'bin', OutlineKind][] = [['case', 'rect'], ['case', 'round'], ['canister', 'round'], ['canister', 'rect'], ['tipout', 'rect'], ['tipout', 'round'], ['bin', 'rect']]
const make = (type: Shape | 'bin', outline: OutlineKind, texture: Texture) => core.build((type === 'bin' ? { kind: 'bin', ...d.bin, texture } : { kind: 'box', ...d.box, shape: type, [type]: { ...d.box[type], outline, texture, grip: false } }) as unknown as Design)
let n = 0, at = 0
for (const { id } of core.samples().textures) for (const [type, outline] of types) {
  if (id === 'none' || at++ % shares !== share) continue
  const name = `${id} on a ${outline} ${type}`
  try {
    const parts = make(type, outline, { kind: id, size: 8, depth: 0.5 }).parts, plain = make(type, outline, { kind: 'none', size: 8, depth: 0.5 }).parts
    let took = 0, less = 0
    parts.forEach((p, i) => {
      const live = mesh.solid(p.node), t0 = performance.now(), f = solid.facts(solid.build(p.node)); took += performance.now() - t0
      if (!f.valid || f.solids !== 1 || Math.abs(live.volume() / f.volume - 1) > 0.005) bad.push(`${name}: ${p.name} valid ${f.valid}, ${f.solids} solids, ${f.volume.toFixed(0)} and ${live.volume().toFixed(0)} mm3`)
      less += mesh.solid(plain[i].node).volume() - live.volume()
    })
    if (less < 100) bad.push(`${name}: only ${less.toFixed(0)} mm3 cut away`)
    slow.push([took, name]); n++
  } catch (e) { bad.push(`${name}: ${String(e).slice(0, 200)}`) }
  mesh.clear(); solid.clear()
}
slow.sort((a, b) => b[0] - a[0])
console.log(`RESULT ${n} built, slowest ${slow.slice(0, 3).map(s => `${Math.round(s[0])} ms ${s[1]}`).join(', ')}, ${bad.length} faults`)
for (const b of bad) console.log('FAULT ' + b)
