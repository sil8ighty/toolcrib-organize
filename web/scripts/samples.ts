// Writes sample STEP, STL and 3MF files to a folder, for opening elsewhere.
import { writeFileSync } from 'node:fs'
import { lay, stl, threemf, weld } from '../src/engine/files.ts'
import type { Design, Rack } from '../src/engine/types.ts'
import { fromSet } from '../src/state.ts'
import { engines } from './engines.ts'
const dir = process.argv[2], { core, mesh, solid } = await engines()
const { bin, rack } = core.defaults(), sets = core.tools(), of = (id: string, m: Partial<Rack>): Design => { const s = sets.find(s => s.id === id)!; return { kind: s.kind, ...fromSet(s, rack), ...m } }
const all: Record<string, Design> = {
  bin: { kind: 'bin', ...bin, nx: 3, ny: 2, cols: [1, 1, 2], rows: [1, 1], labels: ['M4', 'M5', 'M6', 'Nuts', '1/4-20', 'Taps'], base: { ...bin.base, magnets: true } },
  inlay: { kind: 'bin', ...bin, nx: 2, ny: 2, labels: ['Taps'], label_style: 'inlay', lid: 'stack' },
  dividers: { kind: 'bin', ...bin, nx: 3, ny: 2, cols: [1, 1, 1], removable: true, labels: ['A', 'B', 'C'] },
  to_wall: { kind: 'bin', ...bin, nx: 2, ny: 2, cols: [1, 1], labels: ['M4', 'M5'], base: { ...bin.base, magnets: true, over: [0, 0, 17.5, 9.25] } },
  sockets: of('wright-q38std-metric', { lines: 2, step: 8 }), wrenches: of('wright-comb-metric', { gap: 5 }), collets: of('er20-metric', { lines: 2 }),
  leaned: of('wright-comb-metric', { lean: 'long', lean_deg: 45, label_style: 'top', edge: 'round' }), fillets: { kind: 'bin', ...bin, nx: 3, ny: 2, cols: [1, 1, 1], labels: ['M4', 'M5', 'M6'], lip: 'none', edge: 'round', label_style: 'top' },
  rim: { kind: 'bin', ...bin, nx: 3, ny: 2, cols: [1, 1, 1], labels: ['M4', 'M5', 'M6'], rim_on: true }, rim_plain: { kind: 'bin', ...bin, nx: 2, ny: 2, lip: 'none', cutouts: [true, true, false, false], edge: 'round', rim_on: true },
  groups: of('mill-carbide-inch', { by_group: true, wrap: 8, rim_on: true, sizes: [['1/4', 12, 63.5], ['1/2', 10, 76.2], ['1/2', 4, 101.6]].map(([size, qty, length]) => ({ size: String(size), qty: Number(qty), pins: { length: { v: Number(length) }, shank: { v: size === '1/4' ? 6.35 : 12.7 } } })) }),
  shallow: of('drill-fraction', { sunk: 0.25, edge: 'round', edge_size: 2.5, rim_on: true }), mills: of('mill-carbide-inch', { rim_on: true, title: 'FLAT END' }), drills: of('drill-fraction', { hold: 'stand', seat: 20, lines: 3 }), cased: of('mill-hss-inch', { hold: 'case', edge: 'round', base: { ...rack.base, kind: 'grid', magnets: true } }),
}
const truth: Record<string, object> = {}
for (const [name, d] of Object.entries(all)) {
  const o = core.build(d), shapes = o.parts.map(p => solid.build(p.node)), { text } = solid.step(shapes), facts = shapes.map(s => solid.facts(s))
  const items = o.parts.map(p => ({ name: p.name, role: p.role, count: p.count, mesh: lay(weld(mesh.bare(mesh.solid(p.node))), p, false) }))
  writeFileSync(`${dir}/${name}.step`, text); writeFileSync(`${dir}/${name}.stl`, stl(items[0].mesh)); writeFileSync(`${dir}/${name}.3mf`, threemf(items))
  truth[name] = { volumes: facts.map(f => f.volume), solids: facts.map(f => f.solids), size: o.size, label: o.parts.some(p => p.role === 'label'), copies: items.map(i => i.count) }
  solid.clear()
}
writeFileSync(`${dir}/truth.json`, JSON.stringify(truth))
