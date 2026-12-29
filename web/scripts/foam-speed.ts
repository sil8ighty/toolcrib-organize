// Times a 450 x 300 insert with 30 tool-shaped pockets in both engines.
import { engines } from './engines.ts'
import type { Loop, Node, P2, Seg } from '../src/engine/types.ts'
const { mesh, solid } = await engines()
// A plier-like outline: 40 arcs, the shape a traced photo gives.
const outline = (cx: number, cy: number, a: number, n = 40): Loop => {
  const at = (t: number): P2 => { const r = 1 + 0.18 * Math.sin(3 * t) + 0.08 * Math.sin(7 * t), x = 30 * r * Math.cos(t), y = 13 * r * Math.sin(t); return [cx + x * Math.cos(a) - y * Math.sin(a), cy + x * Math.sin(a) + y * Math.cos(a)] }
  const segs: Seg[] = []
  for (let i = 0; i < n; i++) segs.push({ arc: [at((i + 0.5) / n * 2 * Math.PI), at((i + 1) / n * 2 * Math.PI)] })
  return { start: at(0), segs }
}
const tools: Node[] = []
for (let i = 0; i < 30; i++) {
  const x = -187.5 + (i % 6) * 75, y = -120 + Math.floor(i / 6) * 60, z = 20 - (i % 4) * 4
  tools.push({ op: 'prism', axis: 'z', at: z, h: 40, loops: [outline(x, y, 0.2)] }, { op: 'cone', x: x + 14, y: y + 14, z: z + 2, r1: 9, r2: 9, h: 40 })
}
const n: Node = { op: 'cut', base: { op: 'stack', x: 0, y: 0, secs: [{ w: 450, d: 300, r: 5, z: 0 }, { w: 450, d: 300, r: 5, z: 40 }] }, tools }
for (let i = 0; i < 3; i++) {
  let t = performance.now(); const m = mesh.solid(n), v = m.volume(), a = performance.now() - t
  t = performance.now(); const s = solid.build(n), b = performance.now() - t, f = solid.facts(s); t = performance.now(); const { back } = solid.step([s])
  console.log(`foam 30 pockets: preview ${a.toFixed(0)} ms, exact ${b.toFixed(0)} ms, STEP out and back ${(performance.now() - t).toFixed(0)} ms, valid ${f.valid}/${back.valid}, solids ${f.solids}/${back.solids}, volume differs ${((v / f.volume - 1) * 100).toFixed(4)}%`)
  mesh.clear(); solid.clear()
}
