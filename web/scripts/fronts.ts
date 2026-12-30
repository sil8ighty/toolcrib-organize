// Random bins with open fronts, cards, grips or slotted lanes: both engines,
// loose parts that slide in, and a shallower bin stacked on each. node scripts/fronts.ts <first seed> <seconds>
import { bounds, lay, verify, weld } from '../src/engine/files.ts'
import type { Bin } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice, random } from './random.ts'

const first = +(process.argv[2] ?? 1), limit = +(process.argv[3] ?? 40) * 1000, { core, mesh, solid } = await engines(), { bin, rack } = core.defaults(), sets = core.tools(), bad: string[] = [], t0 = performance.now()
let done = 0, stacked = 0, cards = 0, plates = 0, refused = 0, slowest = 0
for (let seed = first; performance.now() - t0 < limit; seed++) {
  const r = dice(seed + 5e5), num = (a: number, b: number) => +(a + r() * (b - a)).toFixed(2), d = random(seed, bin, rack, sets)
  if (d.kind !== 'bin') continue
  const open = r() < 0.85, b: Bin = { ...d, open_front: open, front_h: r() < 0.5 ? 0 : num(6, 50), front_run: r() < 0.5 ? 0 : num(10, 90), card: open && r() < 0.7, card_text: ['M4 NUTS', '1/4-20 x 3/4', 'Q & A', ''][Math.floor(r() * 4)], grip: r() < 0.5, vents: r() < 0.15, base: { ...d.base, half: false, over: [0, 0, 0, 0] }, nx: 1 + Math.floor(r() * 3), ny: 1 + Math.floor(r() * 4), units: 4 + Math.floor(r() * 9) }
  if (r() < 0.4) Object.assign(b, { slots: true, open_front: false, slot_step: num(6, 40), cradle: r() < 0.6, plate_fit: num(0.05, 0.3), ny: 2 + Math.floor(r() * 3), units: 3 + Math.floor(r() * 5), custom_height: false, cols: Array(1 + Math.floor(r() * 3)).fill(1), plates: ['1/4, 5/16, 3/8', ',,', 'M6'] })
  const say = (t: string) => bad.push(`${seed}: ${t}`)
  try {
    let o; try { o = core.build({ ...b, kind: 'bin' }) } catch (e) { if (/panic|unreachable/.test(String(e))) say(String(e)); refused++; continue }
    const t = performance.now(), live = o.parts.map(p => mesh.solid(p.node)), whole = o.parts[1]?.role === 'rim' ? mesh.join(live[0], live[1]) : live[0]
    o.parts.forEach((p, i) => { if (p.role === 'card') { cards++; for (const up of [0, 2, 8, 30]) if (mesh.overlap(whole, live[i].translate(0, 0, up)) > 0.02) say(`card touches ${up} mm up`)
      if (mesh.overlap(whole, live[i].translate(0, -0.6, 0)) < 1) say('card can fall out of the front') } })
    o.parts.forEach((p, i) => { if (p.role !== 'plate') return
      plates++; const a = 25 * Math.PI / 180
      for (const up of [0, 3, 12, 60]) { const v = mesh.overlap(whole, live[i].translate(0, up * Math.sin(a), up * Math.cos(a))); if (v > 0.02) say(`${p.name} touches by ${v.toFixed(2)} ${up} mm up`) }
      for (const by of [-1, 1]) if (mesh.overlap(whole, live[i].translate(0, by, 0)) < 0.3) say(`${p.name} is not held ${by < 0 ? 'in front' : 'behind'}`)
      const q = bounds(lay(weld(mesh.bare(live[i])), p, false).positions), thick = q.hi[2] - q.lo[2]; if (thick > 2.25 || thick < 1.55) say(`${p.name} does not lie flat: ${thick.toFixed(2)}`) })
    // Standard feet have 0.35 mm of play, so they touch nothing in place and are caught just below.
    const cells = +(o.notes.find(n => n.text.startsWith('Stack bins'))?.text.match(/up to (\d+)/)?.[1] ?? 0)
    if (cells) for (const ny of [cells, b.ny]) {
      const up = core.build({ kind: 'bin', ...bin, base: { ...bin.base, clearance: b.base.clearance }, nx: b.nx, ny }), h = b.custom_height ? b.height : b.units * 7, s = mesh.solid(up.parts[0].node), back = (o.size[1] - up.size[1]) / 2
      const sits = mesh.overlap(whole, s.translate(0, back, h + 0.01)), low = mesh.overlap(whole, s.translate(0, back, h - 0.7))
      stacked++; if (sits > 0.05) say(`a ${ny}-deep bin on top overlaps by ${sits.toFixed(2)}`); if (low < 1) say(`nothing holds a ${ny}-deep bin on top`)
    }
    const shapes = o.parts.map(p => solid.build(p.node)), { text, back } = solid.step(shapes), plain = live.map(m => weld(mesh.bare(m))), closed = plain.map(p => mesh.closed(p.positions, p.indices))
    for (const c of verify(o.parts, { step: text, back, parts: shapes.map(s => ({ facts: solid.facts(s) })) }, closed)) if (!c.ok) say(c.text)
    slowest = Math.max(slowest, performance.now() - t); done++
  } catch (e) { say(String(e).slice(0, 160)) }
  mesh.clear(); solid.clear()
}
console.log(`${done} bins, ${cards} cards, ${plates} plates, ${stacked} stacked, ${refused} refused, slowest ${Math.round(slowest)} ms, ${bad.length} faults`); for (const b of bad.slice(0, 12)) console.log('  ' + b)
