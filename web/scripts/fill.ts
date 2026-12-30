// Fit max on random cutter holders: the holder keeps its size, and no larger quantity goes in it.
// Arguments: first seed, how many, seconds.
import { engines } from './engines.ts'
import { random } from './random.ts'
import { fillUp, type RackDesign } from '../src/state.ts'
const { core, mesh } = await engines(), { bin, rack } = core.defaults(), sets = core.tools()
const [first, many, secs] = [+process.argv[2] || 1, +process.argv[3] || 1000, +process.argv[4] || 40], end = performance.now() + secs * 1000
const bad: string[] = [], said: Record<string, number> = {}, ms: number[] = []; let done = 0, solids = 0, grew = 0
for (let seed = first; seed < first + many && performance.now() < end; seed++) {
  const d = random(seed, bin, rack, sets) as RackDesign
  if (d.kind !== 'cutter') continue
  let was; try { was = core.build(d) } catch { continue }
  const i = seed % d.sizes.length, t = performance.now(), r = fillUp(core, d, d, i); ms.push(performance.now() - t)
  if (typeof r === 'string') { const k = r.replace(/for \S+ |one \S+\./, ''); said[k] = (said[k] ?? 0) + 1; if (!d.width && !d.depth && was.size[1] < 1000) bad.push(`${seed}: refused, though it holds what it has now`); continue }
  done++; if (r.n > Math.max(1, d.sizes[i].qty ?? 1)) grew++
  const o = core.build(r.rack), over = d.base.kind === 'grid' ? d.base.over : [0, 0, 0, 0]
  for (const k of [0, 1]) { const ask = k ? d.depth : d.width, most = Math.max(ask > 0 ? ask + over[k] + over[k + 2] : 0, ask > 0 ? 0 : was.size[k]); if (o.size[k] > most + 0.51) bad.push(`${seed}: side ${k} went from ${was.size[k]} to ${o.size[k]}, asked ${ask}`) }
  if (o.refs.length !== r.rack.sizes.reduce((n, s) => n + Math.max(1, s.qty ?? 1), 0)) bad.push(`${seed}: ${o.refs.length} tools drawn`)
  // Try every larger quantity, not only the ones the search looked at.
  for (let q = r.n + 1; q <= Math.min(200, r.n + 40); q++) {
    try { const m = core.build({ ...r.rack, sizes: r.rack.sizes.map((s, k) => k === i ? { ...s, qty: q } : s) }); if (m.size[0] <= o.size[0] + 0.01 && m.size[1] <= o.size[1] + 0.01) { bad.push(`${seed}: says ${r.n} but ${q} fit`); break } } catch { /* Too many, or too narrow. */ }
  }
  if (done % 12 === 0 && o.refs.length < 60) { // The real shapes: no cutter may touch the holder.
    solids++; const body = mesh.solid(o.parts[0].node)
    for (const f of o.refs) { const v = mesh.overlap(body, mesh.solid(f.node)); if (v > 0.05) { bad.push(`${seed}: a cutter cuts ${v.toFixed(2)} mm3 into the holder`); break } }
  }
}
ms.sort((a, b) => a - b)
console.log(JSON.stringify({ filled: done, grew, solids, said, typical: Math.round(ms[ms.length >> 1]), slowest: Math.round(ms.at(-1) ?? 0), faults: bad.length, bad: bad.slice(0, 8) }))
