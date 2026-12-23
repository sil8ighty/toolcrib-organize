import { engines } from './engines.ts'
import type { Design, Rack } from '../src/engine/types.ts'
const { core, mesh, solid } = await engines()
const { bin, rack } = core.defaults(), sets = core.tools()
const from = (id: string, pick: (s: string) => boolean, more: Partial<Rack> = {}): Design => {
  const s = sets.find(s => s.id === id)!
  return { kind: s.kind, ...rack, system: s.system, points: s.points || 6, drive: s.drive || 9.525, ...more, sizes: s.rows.filter(r => pick(r.size)).map(r => ({ size: r.size, pins: Object.fromEntries(Object.entries(r.dims).map(([k, v]) => [k, { v, published: true }])) })) }
}
const cases: [string, Design][] = [
  ['bin default', { kind: 'bin', ...bin }],
  ['bin 3x2x6, 6 compartments, labels', { kind: 'bin', ...bin, nx: 3, ny: 2, cols: [1, 1, 1], rows: [1, 1], labels: ['M3', 'M4', 'M5', 'M6', '1/4-20', 'Nuts'], base: { ...bin.base, magnets: true } }],
  ['bin inlay, vents, cutouts, lid', { kind: 'bin', ...bin, nx: 2, ny: 2, labels: ['Taps'], label_style: 'inlay', vents: true, cutouts: [false, false, true, true], lid: 'stack' }],
  ['bin light, removable', { kind: 'bin', ...bin, nx: 3, ny: 2, removable: true, cols: [1, 1, 1], base: { ...bin.base, light: true, magnets: true } }],
  ['bin flat, slope, no lip', { kind: 'bin', ...bin, base: { ...bin.base, kind: 'flat' }, lip: 'none', slope: 8, scoop: false }],
  ['bin half grid', { kind: 'bin', ...bin, nx: 1.5, ny: 1 }],
  ['sockets 3/8 10-19', from('wright-q38std-metric', s => +s >= 10)],
  ['sockets stepped, grid', from('wright-q38std-metric', s => +s >= 8, { lines: 2, step: 10, base: { ...bin.base, magnets: true }, hold_magnet: true, hex: 'down' })],
  ['wrenches 8-19', from('wright-comb-metric', s => +s >= 8 && +s <= 19)],
  ['collets', from('er20-metric', () => true)],
]
for (const [name, d] of cases) {
  try {
    const t0 = performance.now(), o = core.build(d), t1 = performance.now()
    const parts = o.parts.map(p => ({ p, m: mesh.solid(p.node) })), t2 = performance.now()
    let worst = 0
    for (const r of o.refs) for (const { m } of parts) worst = Math.max(worst, m.intersect(mesh.solid(r.node)).volume())
    console.log(`${name}: core ${(t1 - t0).toFixed(1)} ms, preview ${(t2 - t1).toFixed(0)} ms, size ${o.size.map(v => v.toFixed(1))}, tool overlap ${worst.toFixed(3)} mm3`)
    for (const n of o.notes) console.log('   ', n.level, n.text)
    for (const { p, m } of parts) {
      const t = performance.now(), s = solid.build(p.node), f = solid.facts(s), dt = performance.now() - t
      console.log(`    ${p.name}: exact ${dt.toFixed(0)} ms valid=${f.valid} solids=${f.solids} vol=${(f.volume / 1000).toFixed(3)} vs ${(m.volume() / 1000).toFixed(3)} (${((m.volume() / f.volume - 1) * 100).toFixed(3)}%) ${m.status()} ${JSON.stringify(f.kinds)}`)
    }
  } catch (e) { console.log(name, 'FAILED', e) }
  mesh.clear(); solid.clear()
}
