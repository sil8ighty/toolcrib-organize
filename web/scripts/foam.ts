// Random foam boards, built by both engines and compared with plain arithmetic.
// node scripts/foam.ts <first seed> <count> [folder for DXF files]
import { writeFileSync } from 'node:fs'
import { stl } from '../src/engine/files.ts'
import type { Foam, FoamTool, Outline, P2, Part } from '../src/engine/types.ts'
import { formed, path, pieces } from '../src/foam/outline.ts'
import { floorOf, itemOf } from '../src/foam/edit.ts'
import { engines } from './engines.ts'
import { dice } from './random.ts'

const first = +(process.argv[2] ?? 1), count = +(process.argv[3] ?? 30), dir = process.argv[4], { core, mesh, solid } = await engines(), bad: string[] = [], made: number[] = []
/** Area by the shoelace rule plus the caps of the arcs. */
const area = (o: Outline) => pieces(o).reduce((s, { a, b, k }) => { const t = 4 * Math.atan(k), c = Math.hypot(b[0] - a[0], b[1] - a[1]), r = Math.abs(k) > 1e-9 ? c * (1 + k * k) / (4 * Math.abs(k)) : 0; return s + (a[0] * b[1] - b[0] * a[1]) / 2 + Math.sign(k) * r * r / 2 * (Math.abs(t) - Math.sin(Math.abs(t))) }, 0)
for (let seed = first; seed < first + count; seed++) {
  const r = dice(seed), num = (lo: number, hi: number) => +(lo + r() * (hi - lo)).toFixed(2), yes = (p = 0.5) => r() < p, one = <T,>(l: readonly T[]) => l[Math.floor(r() * l.length)], t0 = performance.now(), say = (t: string) => bad.push(`${seed}: ${t}`)
  try {
    const make = yes(0.7) ? 'foam' as const : 'print' as const
    let f: Foam = { ...core.defaults().foam, w: num(120, 700), d: num(100, 600), h: num(12, 60), corner: num(0, 12), top: yes(0.7) ? num(1, 5) : 0, make, bit: yes(0.3) ? num(2, 8) : 0, label_depth: num(0.4, 3), tools: [], items: [], labels: [] }
    for (let i = 0, n = 1 + Math.floor(r() * 7); i < n; i++) {
      // Traced shapes: wavy blobs and bent sides, long and short.
      const l = num(30, Math.min(220, f.d * 0.8)), w = num(8, l * 0.6), m = 8 + Math.floor(r() * 14), kind = one(['rect', 'round', 'slot', 'blob', 'blob', 'blob'] as const)
      const t: FoamTool = kind === 'blob' ? { id: 't' + i, name: `Tool ${i}`, form: null, thick: num(3, 35), outline: Array.from({ length: m }, (_, k) => { const a = k / m * 2 * Math.PI, q = num(0.7, 1); return [w / 2 * q * Math.cos(a), l / 2 * q * Math.sin(a), yes(0.6) ? num(-0.15, 0.3) : 0] }) }
        : { id: 't' + i, name: `Shape ${i}`, thick: 0, form: { kind, w, l: kind === 'round' ? w : l, r: num(0, w / 2) }, outline: [] }
      const it = { ...itemOf(f, t), depth: yes(0.15) ? 0 : num(1, f.h - floorOf(f)), clear: num(0, 3), flip: yes(0.3), grip: one(['none', 'none', 'both', 'left', 'right'] as const), grip_d: num(12, 30), grip_at: num(0, 1), turn: num(0, 360) }
      f = { ...f, tools: [...f.tools, t], items: [...f.items, it] }
      if (yes(0.4)) f.labels.push({ id: 'l' + i, text: one(['10 mm', '#2 PHILLIPS', '1/2"']), of: it.id, x: 0, y: 0, turn: 0, size: num(4, 9) })
    }
    const p = core.pack(f); f = { ...f, items: p.items.filter(i => !p.left.includes(i.id)) }; f.labels = f.labels.filter(l => f.items.some(i => i.id === l.of)); f.tools = f.tools.filter(t => f.items.some(i => i.tool === t.id))
    const b = core.foam(f); if (b.notes.some(n => /into each other|off the edge/.test(n.text))) say('arranged, but ' + b.notes[0].text)
    // The page draws and edits shapes itself, so its shapes must be the core's.
    for (const t of f.tools) if (t.form) { const i = f.items.find(i => i.tool === t.id)!, c = b.cuts.find(c => c.id === i.id)!; if (Math.abs(area(formed(t.form)) - area(c.tool)) > 0.01) say(`${t.form.kind} differs from the page`) }
    for (const c of b.cuts) for (const l of c.loops) if (/NaN|Infinity/.test(path(l, f.d))) say('a path that cannot be drawn')
    const vol = (parts: Part[], full: boolean) => parts.reduce((s, q) => { const m = mesh.solid(q.node), v = m.volume(), ck = mesh.closed(mesh.bare(m).positions, mesh.bare(m).indices); if (!ck.ok) say(`${q.name} is not closed`); if (full) { const x = solid.facts(solid.build(q.node)); if (!x.valid || !x.solids) say(`${q.name} is broken`); if (Math.abs(x.volume / v - 1) > 0.004) say(`${q.name}: engines ${x.volume.toFixed(1)} and ${v.toFixed(1)}`) } return s + v * q.count }, 0)
    const whole = vol(core.solid(f, true, null), true), colors = vol(core.solid(f, false, null), seed % 3 === 0), tiles = vol(core.solid(f, true, [180, 200] as P2), seed % 3 === 1)
    if (Math.abs(colors / whole - 1) > 1e-3) say(`colors add up to ${colors.toFixed(0)}, not ${whole.toFixed(0)}`)
    if (Math.abs(tiles / whole - 1) > 1e-3) say(`printer pieces add up to ${tiles.toFixed(0)}, not ${whole.toFixed(0)}`)
    const plain = (f.w * f.d - (4 - Math.PI) * f.corner ** 2) * f.h - b.cuts.reduce((s, c) => s + c.loops.reduce((a, l) => a + area(l), 0) * (c.through ? f.h : c.depth), 0) - b.labels.reduce((s, l) => s + l.loops.reduce((a, o) => a + area(o), 0) * f.label_depth, 0)
    if (Math.abs(plain / whole - 1) > 0.003) say(`arithmetic says ${plain.toFixed(0)}, the solid ${whole.toFixed(0)}`)
    if (dir) for (const inch of [false, true]) { writeFileSync(`${dir}/${seed}${inch ? 'in' : 'mm'}.dxf`, core.sheet(f, 'dxf', inch)); if (!inch) writeFileSync(`${dir}/${seed}.json`, JSON.stringify({ w: f.w, d: f.d, corner: f.corner, cuts: b.cuts.map(c => ({ through: c.through, depth: c.depth, area: c.loops.reduce((a, l) => a + area(l), 0), bounds: c.bounds })) })) }
    if (dir && seed === first) { const q = core.solid(f, true, null)[0]; writeFileSync(`${dir}/one.stl`, stl(mesh.bare(mesh.solid(q.node)))) }
    solid.clear(); made.push(performance.now() - t0)
  } catch (e) { say('stopped: ' + (e as Error).message) }
}
made.sort((a, b) => a - b)
console.log(`${made.length} boards, ${bad.length} faults, typical ${made[made.length >> 1]?.toFixed(0)} ms, slowest ${made.at(-1)?.toFixed(0)} ms`); for (const t of bad) console.log(t)
