// Writes a whole drawer as one STEP file, with its true volumes, to a folder.
import { writeFileSync } from 'node:fs'
import type { Group } from '../src/engine/solid.ts'
import { add, blocks, called, closeGaps, fromSet, made, matrix, type Project } from '../src/state.ts'
import type { Output } from '../src/engine/types.ts'
import { engines } from './engines.ts'
const dir = process.argv[2], { core, mesh, solid } = await engines(), { bin, rack, drawer } = core.defaults(), sets = core.tools(), of = (id: string) => fromSet(sets.find(s => s.id === id)!, rack)
let p = { kind: 'drawer', bin, socket: rack, wrench: rack, collet: rack, cutter: rack, hand: rack, slant: rack, rail: rack, steps: rack, unit: 'mm', printer: [256, 256, 256], drawer: { ...drawer, style: 'magnets', screws: true }, items: [], drawers: [], at: '', editing: null, foam: core.defaults().foam, box: core.defaults().box } as Project
for (const d of [{ kind: 'socket' as const, ...of('wright-q38std-metric'), lines: 2 }, { kind: 'wrench' as const, ...of('wright-comb-metric') }, { kind: 'collet' as const, ...of('er20-metric'), lines: 2 }, ...Array(4).fill({ kind: 'bin' as const, ...bin, nx: 2, ny: 2, labels: ['Ø5 é'] })]) p = add(core, p, d)!.p
p.items.at(-1)!.turn = 1
if (process.argv[3] === 'walls') p = closeGaps(core, p, [256, 256])
const spots = blocks(core, p), plan = core.plan(p.drawer, spots), all = new Map<string, Group>()
core.plates(p.drawer, [256, 256]).pieces.forEach((x, i) => all.set('plate' + i, { name: `Baseplate ${i + 1}`, parts: x.parts, at: x.at.map(a => matrix(a.x, a.y, 0, a.turn, x.size[0], x.size[1])) }))
p.items.forEach((i, k) => { const key = JSON.stringify(i.design), m = matrix(i.x, i.y, plan.floor, i.turn, spots[k].w, spots[k].d), g = all.get(key); if (g) g.at.push(m); else all.set(key, { name: called(i.design, 'mm'), parts: (made(core, i.design) as Output).parts, at: [m] }) })
const t = performance.now(), a = solid.assemble([...all.values()])
let volume = 0; for (const g of all.values()) for (const q of g.parts) volume += mesh.solid(q.node).volume() * g.at.length * (1 + q.copies.length)
writeFileSync(`${dir}/drawer.step`, a.step)
writeFileSync(`${dir}/drawer.json`, JSON.stringify({ volume: a.volume, solids: a.solids, size: [p.drawer.width, p.drawer.depth] }))
console.log({ ms: Math.round(performance.now() - t), MB: +(a.step.length / 1e6).toFixed(1), solids: a.solids, back: a.back.solids, valid: a.back.valid, volume: a.volume, backVolume: a.back.volume, preview: volume, troubles: plan.troubles, products: [...new Set(a.step.match(/=PRODUCT\('[^']*'/g))] })
