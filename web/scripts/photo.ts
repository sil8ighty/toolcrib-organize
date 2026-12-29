// Measures rendered photos of tools whose sizes are known.
// node scripts/photo.ts <folder> <photo> <coin|letter|foam>
import { readFileSync, writeFileSync } from 'node:fs'
import { Core } from '../src/engine/core.ts'
import type { Found, Known, Outline, P2, Quad } from '../src/engine/types.ts'
import { flatten } from '../src/foam/outline.ts'
import { like, lying, ovalPath } from '../src/foam/photo.ts'
const [dir, name, by, size = '2200'] = process.argv.slice(2), core = await Core.load(readFileSync(new URL('../src/assets/core.wasm', import.meta.url)))
const rgba = new Uint8Array(readFileSync(`${dir}/${name}.${size}.rgba`)), w = +size, h = w * 3 / 4, truth = JSON.parse(readFileSync(`${dir}/${name}.json`, 'utf8')) as Record<string, { l: number; w: number; t: number; x: number; y: number; area: number }>
const find = (inside: P2[], skip: P2[][]) => core.look<Found>({ cmd: 'find', ask: { w, h, inside, skip, sense: 0.5, marks: false } }, rgba).value
let t = performance.now(); const first = find([], []), ms = performance.now() - t
let known: Known, inside: P2[] = [], skip: P2[][] = []
if (by === 'coin') {
  const c = first.pieces.filter(p => p.oval[5] < 0.035 && p.oval[3] / p.oval[2] > 0.65 && !p.clipped).sort((a, b) => a.oval[5] - b.oval[5])[0]
  if (!c) throw new Error('no coin found')
  const [x, y, a, b, rot] = c.oval; known = { kind: 'coin', at: [x, y], a, b, rot, d: 24.26, t: 1.75 }; skip = [ovalPath(x, y, a, b, rot)]
} else {
  const s: P2 = by === 'foam' ? [400, 300] : [215.9, 279.4], q = first.quads.filter(q => like(q, ...s) > 0.8)[0]
  if (!q) throw new Error('no sheet found')
  const pts = core.look<Quad>({ cmd: 'settle', w, h, pts: q }, rgba).value, turn = by !== 'foam' && lying(pts) !== s[0] > s[1]
  known = { kind: 'rect', pts, w: turn ? s[1] : s[0], l: turn ? s[0] : s[1] }; inside = pts
}
const view = core.view(known, { w, h, f35: 26, height: null }), found = find(inside, skip)
console.log(`${name}: ${ms.toFixed(0)} ms, tilt ${view.tilt.toFixed(1)}, height ${view.cam[2].toFixed(0)}, likely error ${view.error.toFixed(2)}, ${found.pieces.length} pieces, rough ${found.rough.toFixed(1)}`)
let worst = 0
const size2 = (o: Outline) => Math.abs(flatten(o).reduce((s, p, i, l) => { const q = l[(i + 1) % l.length]; return s + (p[0] * q[1] - q[0] * p[1]) / 2 }, 0))
const seen = found.pieces.map(p => ({ p, at: core.shape(view, p.pts, 10, 0.2).at }))
// Only the foam gives real positions. Around a coin the photo's own middle is zero, which is also the scene's.
for (const [k, v] of Object.entries(truth)) {
  const near = seen.map(s => ({ ...s, far: Math.hypot(s.at[0] - v.x, s.at[1] - v.y) })).sort((a, b) => a.far - b.far)[0]
  if (!near || near.far > 25) { console.log(`  ${k}: NOT FOUND`); worst = 99; continue }
  const s = core.shape(view, near.p.pts, v.t, 0.2, k !== 'driver'), dl = s.length - v.l, dw = s.width - v.w; worst = Math.max(worst, Math.abs(dl), Math.abs(dw))
  console.log(`  ${k.padEnd(7)} ${s.length.toFixed(2)} × ${s.width.toFixed(2)}  real ${v.l.toFixed(2)} × ${v.w.toFixed(2)}  off ${dl.toFixed(2)}, ${dw.toFixed(2)}  area ${((size2(s.outline) / v.area - 1) * 100).toFixed(1)}%  points ${s.outline.length}  moved ${Math.hypot(s.at[0] - v.x, s.at[1] - v.y).toFixed(2)}`)
}
if (process.env.DUMP) writeFileSync(`${dir}/${name}.found`, JSON.stringify({ ...found, known }))
console.log(`  worst ${worst.toFixed(2)} mm`)
