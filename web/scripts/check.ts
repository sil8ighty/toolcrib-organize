// Builds random designs the way an export does and reports every one that
// fails. Usage: node scripts/check.ts <first seed> <count> [seconds]
import { lay, bounds, rides, stl, threemf, verify, weld } from '../src/engine/files.ts'
import type { Exported } from '../src/engine/exact.worker.ts'
import { engines } from './engines.ts'
import { random as design } from './random.ts'

const [first, count, limit] = [+process.argv[2] || 1, +process.argv[3] || 5, (+process.argv[4] || 50) * 1000]
const { core, mesh, solid } = await engines()
const { bin, rack } = core.defaults(), sets = core.tools(), random = (n: number) => design(n, bin, rack, sets)

if (process.argv[2] === 'show') { for (const n of process.argv.slice(3)) { const d = random(+n) as unknown as Record<string, unknown>; console.log(n, JSON.stringify({ ...d, sizes: (d.sizes as { size: string }[] | undefined)?.map(r => r.size) })) } process.exit() }
const long: string[] = [], began = performance.now(), slow: number[] = [], bad: string[] = [], refused: Record<string, number> = {}
let done = 0
for (let seed = first; seed < first + count && performance.now() - began < limit; seed++) {
  const d = random(seed)
  let o
  try { o = core.build(d) } catch (e) {
    const m = (e as Error).message
    if (/panic|unreachable|memory/i.test(m)) { bad.push(`${seed} ${d.kind}: core ${m}`); break }
    const key = m.replace(/[\d.]+/g, 'N'); refused[key] = (refused[key] ?? 0) + 1; continue
  }
  done++
  try {
    const live = o.parts.map(p => mesh.solid(p.node)), t = performance.now()
    let hit = 0
    for (const r of o.refs) for (const m of live) hit = Math.max(hit, mesh.overlap(m, mesh.solid(r.node)))
    if (hit > 0.05) bad.push(`${seed} ${d.kind}: tool overlaps by ${hit.toFixed(2)} mm3`)
    // Loose parts must go into the bin without touching it.
    o.parts.forEach((p, i) => { if (p.role === 'divider' || p.role === 'lid' || p.role === 'card') { const whole = o.parts[1]?.role === 'rim' ? mesh.join(live[0], live[1]) : live[0]; let v = mesh.overlap(whole, live[i])
      // It must also slide in: check it part way up, through the lip.
      if (p.role === 'divider' || p.role === 'card') for (const up of [6, 15, 40]) v += mesh.overlap(whole, live[i].translate(0, 0, up))
      if (v > 0.05) bad.push(`${seed} ${d.kind}: ${p.name} overlaps the bin by ${v.toFixed(2)} mm3`) } })
    const shapes = o.parts.map(p => solid.build(p.node)), { text, back } = solid.step(shapes)
    const e: Exported = { step: text, back, parts: shapes.map(s => ({ facts: solid.facts(s) })) }
    slow.push(performance.now() - t); if (slow.at(-1)! > 9000) long.push(`${seed} ${d.kind} ${Math.round(slow.at(-1)!)} ms`)
    const plain = live.map(m => weld(mesh.bare(m))), closed = plain.map(p => mesh.closed(p.positions, p.indices))
    for (const c of verify(o.parts, e, closed)) if (!c.ok)
      bad.push(`${seed} ${d.kind}: ${c.text} | ${o.parts.map((p, i) => `${p.name} valid=${e.parts[i].facts.valid} solids=${e.parts[i].facts.solids} vol=${e.parts[i].facts.volume.toFixed(1)}/${live[i].volume().toFixed(1)}/${closed[i].volume.toFixed(1)} ${closed[i].status}`).join('; ')} back=${back.valid},${back.solids},${back.volume.toFixed(1)}`)
    // The outside size told to the user must match the solid.
    // Second-color labels count: they stand on the body.
    const { lo, hi } = bounds(Float32Array.from(plain.filter((_, i) => i === 0 || rides(o.parts[i].role)).flatMap(p => [...p.positions])))
    for (let i = 0; i < 3; i++) if (Math.abs(hi[i] - lo[i] - o.size[i]) > 0.25) bad.push(`${seed} ${d.kind}: axis ${i} is ${(hi[i] - lo[i]).toFixed(2)} but says ${o.size[i].toFixed(2)}`)
    // A colored rim takes nothing away from the plain body.
    if (o.rim !== null) { const one = mesh.solid(core.build({ ...d, rim_on: false }).parts[0].node).volume(), two = live[0].volume() + live[1].volume(); if (Math.abs(one - two) > 0.5) bad.push(`${seed} ${d.kind}: body and rim make ${two.toFixed(1)} of ${one.toFixed(1)} mm3`) }
    const items = o.parts.map((p, i) => ({ name: p.name, role: p.role, count: p.count, color: p.color, mesh: lay(plain[i], p, false) }))
    if (stl(items[0].mesh).length < 200 || threemf(items).length < 200) bad.push(`${seed}: empty file`)
  } catch (e) { bad.push(`${seed} ${d.kind}: threw ${String((e as Error)?.message ?? e).slice(0, 200)}`) }
  try { mesh.clear(); solid.clear() } catch (e) { bad.push(`${seed}: engine lost, ${e}`); break }
}
slow.sort((x, y) => x - y)
console.log(JSON.stringify({ first, done, refused, bad, long, median: Math.round(slow[slow.length >> 1] ?? 0), worst: Math.round(slow.at(-1) ?? 0) }))
