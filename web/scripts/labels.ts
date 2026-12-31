// Random holders with every label style: letters must stay on the holder they are printed on.
// Usage: node scripts/labels.ts <first seed> <count> [seconds]
import { bounds } from '../src/engine/files.ts'
import type { Design, Output } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice, random } from './random.ts'

const [first, count, limit] = [+process.argv[2] || 1, +process.argv[3] || 40, (+process.argv[4] || 40) * 1000]
const { core, mesh } = await engines(false), { rack, bin } = core.defaults(), { stands, forms } = core.samples(), sets = core.tools()
const bad: string[] = [], kinds: Record<string, number> = {}, began = performance.now()
for (let seed = first; seed < first + count && performance.now() - began < limit; seed++) {
  const r = dice(seed + 3e6), num = (lo: number, hi: number) => +(lo + r() * (hi - lo)).toFixed(2), int = (lo: number, hi: number) => lo + Math.floor(r() * (hi - lo + 1)), yes = (p = 0.5) => r() < p, one = <T,>(l: readonly T[]) => l[int(0, l.length - 1)]
  const what = one(['old', 'old', 'old', 'hand', 'slant', 'steps'] as const), words = ['1/2', '3/8', 'Pg/Qj', 'T25', 'H4', '1/4-20', 'M6', '(10)']
  // Separate letters show up as a part of their own, whatever the style.
  const style = { label_style: one(['top', 'inlay'] as const), label_size: num(3, 14), label_turn: one(['auto', 'across', 'along'] as const), edge: one(['sharp', 'chamfer', 'round'] as const), edge_size: num(0.2, 3), title: yes(0.4) ? one(['Drills', 'Qg/j (1/2)', 'SAE']) : '', font: one(core.samples().fonts).id, rim_on: false }
  let d: Design
  if (what === 'old') { let k = seed * 11; let v = random(k, bin, rack, sets); while (v.kind === 'bin') v = random(k += 1e6, bin, rack, sets); d = { ...v, ...style } as Design }
  else {
    const sizes = Array.from({ length: int(1, 9) }, () => ({ size: one(words), form: what === 'hand' ? one(forms).id : what === 'steps' ? one(stands).id : '', qty: 1, pins: what === 'slant' ? { width: { v: num(4, 45) } } : {} }))
    d = { kind: what, ...rack, ...style, base: { ...rack.base, kind: yes(0.4) ? 'grid' : 'flat' }, sizes, lines: int(1, 4), step: yes(0.8) ? num(3, 40) : 0, fit: num(0.3, 1.5), gap: num(1, 10), hold: what === 'hand' && yes(0.3) ? 'blocks' : 'lay', trough: yes() } as Design
  }
  let o: Output
  try { o = core.build(d) } catch (e) { if (/panic|unreachable|type|field/i.test((e as Error).message)) bad.push(`${seed} ${d.kind}: ${(e as Error).message}`); continue }
  const key = `${d.kind} ${(d as { hold?: string }).hold ?? ''}`; kinds[key] = (kinds[key] ?? 0) + 1
  const box = (role: string) => { const l = o.parts.filter(p => p.role === role).flatMap(p => { const b = bounds(mesh.bare(mesh.solid(p.node)).positions); return [[0, 0, 0], ...p.copies].map(c => [b.lo[0] + c[0], b.lo[1] + c[1], b.hi[0] + c[0], b.hi[1] + c[1]]) }); return l.length ? [0, 1].map(i => Math.min(...l.map(b => b[i]))).concat([2, 3].map(i => Math.max(...l.map(b => b[i])))) : null }
  const body = box('print'), text = box('label')
  if (body && text) { const out = Math.max(body[0] - text[0], body[1] - text[1], text[2] - body[2], text[3] - body[3]); if (out > 0.01) bad.push(`${seed} ${key} ${style.edge} ${style.label_size} ${style.font}${style.title ? ' titled' : ''}: letters stick out ${out.toFixed(2)} mm, ${['left', 'front', 'right', 'back'][[body[0] - text[0], body[1] - text[1], text[2] - body[2], text[3] - body[3]].indexOf(out)]}`) }
  mesh.clear()
}
console.log(JSON.stringify({ first, kinds, faults: bad.length }))
for (const b of bad.slice(0, 40)) console.log(b)
