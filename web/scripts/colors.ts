// Random designs with random sections in color: the sections fill the same body
// with no overlap and no gap, nothing outside it, and both engines agree.
// Usage: node scripts/colors.ts <first seed> <count> [seconds] [quick|full] [kind]
import { writeFileSync } from 'node:fs'
import type { Manifold } from 'manifold-3d'
import type { Exported } from '../src/engine/exact.worker.ts'
import { unzipSync, strFromU8 } from 'fflate'
import { dressed, modern, plain as bare, schemes, shade, shaped, spools, wears } from '../src/colors.ts'
import { grouped, layAll, rides, threemf, verify, weld, type Item } from '../src/engine/files.ts'
import type { Boxed, Design, Output } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice, random } from './random.ts'

const [first, count, limit] = [+process.argv[2] || 1, +process.argv[3] || 40, (+process.argv[4] || 45) * 1000], quick = process.argv[5] === 'quick', only = process.argv[6]
const { core, mesh, solid } = await engines(!quick), { rack, bin, box } = core.defaults(), sets = core.tools()
const bad: string[] = [], refused: Record<string, number> = {}, kinds: Record<string, number> = {}, parts: Record<string, number> = {}, began = performance.now()
let slowest = 0, which = ''
const num3 = (s: string) => s.split(/\s+/).map(Number)
/** Reads both kinds of 3MF back the way the slicers do, and compares what each section weighs and which filament it gets. */
function files(tag: string, o: Output, d: Design) {
  const say = (t: string) => bad.push(`${tag}: ${t}`), flip = d.kind === 'bin' && d.lid === 'flat'
  const items: Item[] = grouped(o.parts.map(part => ({ role: part.role, part, mesh: weld(mesh.bare(mesh.solid(part.node))) }))).flatMap(g => layAll(g, flip).map((m, k) => ({ ...g[k].part, mesh: m, color: shade(d, g[k].part.zone) })))
  const list = spools(items).map(s => s.hex), want = grouped(items).flatMap(g => Array.from({ length: g[0].count }, () => g))
  const weigh = (p: ArrayLike<number>, q: ArrayLike<number>, from = 0, to = q.length / 3) => { let v = 0; for (let t = from; t < to; t++) { const [a, b, c] = [0, 1, 2].map(k => q[t * 3 + k] * 3); v += (p[a] * (p[b + 1] * p[c + 2] - p[b + 2] * p[c + 1]) - p[a + 1] * (p[b] * p[c + 2] - p[b + 2] * p[c]) + p[a + 2] * (p[b] * p[c + 1] - p[b + 1] * p[c])) / 6 } return v }
  for (const slicer of ['bambu', 'prusa'] as const) {
    const z = unzipSync(threemf(items, slicer, list)), model = strFromU8(z['3D/3dmodel.model']), config = strFromU8(z[slicer === 'bambu' ? 'Metadata/model_settings.config' : 'Metadata/Slic3r_PE_model.config'])
    const groups = [...model.matchAll(/<m:colorgroup id="(\d+)"><m:color color="(#\w{6})FF"\/>/g)].map(m => m[2].toLowerCase())
    if (groups.join() !== list.join()) say(`${slicer} lists filaments ${groups}, not ${list}`)
    const objects = new Map([...model.matchAll(/<object id="(\d+)"[^>]*>(.*?)<\/object>/gs)].map(m => [m[1], m[2]])), ids = [...model.matchAll(/ id="(\d+)"/g)].map(m => m[1])
    if (new Set(ids).size !== ids.length) say(`${slicer} uses a number twice`)
    const read = (s: string) => ({ p: [...s.matchAll(/<vertex x="(\S+)" y="(\S+)" z="(\S+)"\/>/g)].flatMap(m => [+m[1], +m[2], +m[3]]), q: [...s.matchAll(/v1="(\d+)" v2="(\d+)" v3="(\d+)"/g)].flatMap(m => [+m[1], +m[2], +m[3]]) })
    const build = [...model.matchAll(/<item objectid="(\d+)" transform="([^"]+)"/g)]
    if (build.length !== want.length) { say(`${slicer} prints ${build.length} objects, not ${want.length}`); return }
    let edge = -Infinity
    build.forEach(([, id, at], n) => {
      const g = want[n], own = config.match(new RegExp(`<object id="${id}"[^>]*>(.*?)</object>`, 's'))?.[1] ?? '', dx = num3(at)[9]
      const parts = slicer === 'bambu'
        ? [...own.matchAll(/<part id="(\d+)".*?key="extruder" value="(\d+)"\/><\/part>/gs)].map((m, k) => { if (objects.get(id)!.match(/objectid="(\d+)"/g)?.[k] !== `objectid="${m[1]}"`) say('a section is not in its object'); const { p, q } = read(objects.get(m[1])!); return { p, n: +m[2], v: weigh(p, q) } })
        : (() => { const { p, q } = read(objects.get(id)!); let last = -1; const all = [...own.matchAll(/<volume firstid="(\d+)" lastid="(\d+)">.*?key="extruder" value="(\d+)"\/><\/volume>/gs)].map(m => { if (+m[1] !== last + 1) say('sections leave triangles out'); last = +m[2]; return { p, n: +m[3], v: weigh(p, q, +m[1], +m[2] + 1) } }); if (last !== q.length / 3 - 1) say('sections do not reach the last triangle'); return all })()
      if (parts.length !== g.length) return say(`${slicer} has ${parts.length} sections in ${g[0].name}, not ${g.length}`)
      parts.forEach((p, k) => { const v = weigh(g[k].mesh.positions, g[k].mesh.indices); if (Math.abs(p.v - v) > Math.max(0.05, v * 2e-4)) say(`${slicer} ${g[k].name} holds ${p.v.toFixed(2)}, not ${v.toFixed(2)}`); if (groups[p.n - 1] !== (g[k].color ?? '#d3d4d9')) say(`${slicer} ${g[k].name} is on filament ${p.n}`) })
      const xs = parts.flatMap(s => s.p.filter((_, i) => i % 3 === 0)), low = parts.reduce((m, s) => s.p.reduce((a, c, i) => i % 3 === 2 && c < a ? c : a, m), Infinity), [x0, x1] = [xs.reduce((a, c) => Math.min(a, c)) + dx, xs.reduce((a, c) => Math.max(a, c)) + dx]
      if (Math.abs(low) > 1e-3) say(`${g[0].name} is ${low} off the bed`); if (x0 < edge + 7.9) say(`${g[0].name} touches the one before`); edge = x1
    })
  }
}
for (let seed = first; seed < first + count && performance.now() - began < limit; seed++) {
  const r = dice(seed + 7e6), num = (lo: number, hi: number) => +(lo + r() * (hi - lo)).toFixed(2), int = (lo: number, hi: number) => lo + Math.floor(r() * (hi - lo + 1)), yes = (p = 0.5) => r() < p, one = <T,>(l: readonly T[]) => l[int(0, l.length - 1)]
  const what = one((['bin', 'bin', 'rack', 'canister', 'tipout', 'case', 'chest'] as const).filter(k => !only || k === only)), words = ['M4', 'DRILL BITS', '1/4-20 x 3/4', 'Q & A']
  const texture = (fresh: Boxed['case']['texture']) => ({ ...fresh, kind: one(['none', 'ribs', 'diagonal', 'hex', 'diamond'] as const), size: num(5, 12), depth: num(0.3, 1) })
  let v: Design | ({ kind: 'box' } & Boxed)
  if (what === 'bin' || what === 'rack') {
    let k = seed * 13, q = random(k, bin, rack, sets); while ((q.kind === 'bin') !== (what === 'bin')) q = random(k += 1e6, bin, rack, sets)
    v = { ...q, label_style: one(['raised', 'engraved', 'raised', 'none']), ...(q.kind === 'bin' ? { sides: [one(['', '', 'BOLTS']), one(['', '', 'M3']), one(['', '', 'M5'])], texture: texture(bin.texture), lid_text: one(['', 'SCREWS']), hang: yes(0.2) ? one(['screws', 'cleat'] as const) : 'none' } : q.kind !== 'wrench' && yes(0.2) ? { hang: 'screws' } : {}) } as Design
  } else {
    const t = () => one(['', ...words])
    v = { kind: 'box', ...box, shape: what,
      canister: { ...box.canister, outline: one(['round', 'hexagon', 'octagon', 'rect'] as const), texture: texture(box.canister.texture), across: num(50, 160), depth: num(50, 160), height: num(40, 140), wall: num(1.6, 4), text: t(), side: t() } as Boxed['canister'],
      tipout: { ...box.tipout, outline: one(['rect', 'rect', 'hexagon', 'round'] as const), texture: texture(box.tipout.texture), width: num(60, 200), depth: num(60, 140), height: num(60, 140), text: t() },
      case: { ...box.case, texture: texture(box.case.texture), width: num(60, 220), depth: num(50, 180), base: num(15, 60), lid: num(8, 40), wall: num(2.4, 5), text: t() },
      chest: { ...box.chest, texture: texture(box.chest.texture), nx: int(1, 4), ny: int(1, 4), drawers: int(1, 3), feet: yes(), labels: [t(), t()] } }
  }
  const tag = `${seed} ${what}${v.kind === 'box' ? '' : ' ' + v.kind}`, rim = { rim_on: v.kind !== 'box' && yes(0.4), rim_h: num(1, 12) }
  let a: Output, b: Output
  try { a = core.build({ ...v, rim_on: false, colors: {} } as Design) } catch (e) { const m = (e as Error).message; if (/panic|unreachable|memory|type|field/i.test(m)) { bad.push(`${tag}: core ${m}`); break } const k = m.replace(/[\d./-]+/g, 'N'); refused[k] = (refused[k] ?? 0) + 1; continue }
  const colors = Object.fromEntries(a.zones.filter(() => yes(0.75)).map(z => [z, one(['#ff0000', '#00ff00', '#0000ff', '#ffff00'])]))
  delete colors.rim
  const t = performance.now(), base_h = yes() ? 0 : num(0.2, 20)
  if (process.env.DUMP) { writeFileSync(process.env.DUMP, JSON.stringify({ plain: { ...v, rim_on: false, colors: {} }, colored: { ...v, ...rim, colors, base_h } })); break }
  try {
    b = core.build({ ...v, ...rim, colors, base_h } as Design)
    if (b.zones.join() !== a.zones.join()) bad.push(`${tag}: sections ${a.zones} became ${b.zones}`)
    for (const p of b.parts) parts[p.zone] = (parts[p.zone] ?? 0) + 1
    // Hosts are the same parts in the same order. What rides is theirs.
    const group = (o: Output) => { const out: { name: string; all: { p: Output['parts'][0]; s: Manifold }[] }[] = []; for (const p of o.parts) { const s = mesh.solid(p.node); if (rides(p.role)) out.at(-1)!.all.push({ p, s }); else out.push({ name: p.name, all: [{ p, s }] }) } return out }
    const [x, y] = [group(a), group(b)], join = (g: { s: Manifold }[]) => g.slice(1).reduce((s, q) => s.add(q.s), g[0].s)
    if (x.map(g => g.name).join() !== y.map(g => g.name).join()) bad.push(`${tag}: parts ${x.map(g => g.name)} became ${y.map(g => g.name)}`)
    y.forEach((g, i) => {
      for (const q of g.all) { if (q.s.isEmpty() || q.s.volume() < 1e-4) bad.push(`${tag}: ${q.p.name} is empty`); if (JSON.stringify([q.p.bed, q.p.motion]) !== JSON.stringify([g.all[0].p.bed, g.all[0].p.motion])) bad.push(`${tag}: ${q.p.name} is not laid like ${g.name}`) }
      const plain = join(x[i].all), now = join(g.all), sum = g.all.reduce((s, q) => s + q.s.volume(), 0), tol = Math.max(0.05, plain.volume() * 2e-6)
      if (sum - now.volume() > tol) bad.push(`${tag}: sections of ${g.name} overlap by ${(sum - now.volume()).toFixed(3)}`)
      const lost = plain.subtract(now).volume(), more = now.subtract(plain).volume(), sunk = g.all.filter(q => q.p.zone === 'text' || q.p.zone === 'pattern').reduce((s, q) => s + q.s.volume(), 0)
      // Raised letters that reach past a tab's edge lose what hung there.
      if (lost > tol + (g.all.some(q => q.p.zone === 'text') ? 1.5 : 0)) bad.push(`${tag}: ${g.name} lost ${lost.toFixed(3)}`)
      if (more > sunk + tol) bad.push(`${tag}: ${g.name} grew ${more.toFixed(3)}, letters and patterns hold ${sunk.toFixed(3)}`)
      const [p, q] = [plain.boundingBox(), now.boundingBox()]; if ([0, 1, 2].some(k => q.min[k] < p.min[k] - 0.002 || q.max[k] > p.max[k] + 0.002)) bad.push(`${tag}: ${g.name} is bigger than it was`)
      for (const q of g.all.slice(1)) if (g.all[0].s.minGap(q.s, 1) > 0.01 && !g.all.some(o => o !== q && o !== g.all[0] && o.s.minGap(q.s, 1) < 0.01)) bad.push(`${tag}: ${q.p.name} does not touch ${g.name}`)
    })
    // Only which sections have a color reaches the core, never the shade.
    const full = { ...v, ...rim, colors, base_h } as Design, bones = (o: Output) => JSON.stringify(o.parts.map(p => ({ ...p, color: 0 })))
    if (bones(core.build(shaped(full))) !== bones(b)) bad.push(`${tag}: another shade makes another shape`)
    if (bones(core.build(bare(full))) !== bones(a)) bad.push(`${tag}: one color is not the plain design`)
    const scheme = one(schemes); if (!wears(dressed(full, scheme, b.zones), scheme, b.zones) || wears(full, scheme, b.zones)) bad.push(`${tag}: scheme ${scheme.name} is not told apart`)
    if (JSON.stringify(modern(full)) !== JSON.stringify(full)) bad.push(`${tag}: reading it back changes it`)
    files(tag, b, full)
    kinds[what] = (kinds[what] ?? 0) + 1
    if (!quick) {
      const shapes = b.parts.map(p => solid.build(p.node)), { text, back } = solid.step(shapes), e: Exported = { step: text, back, parts: shapes.map(s => ({ facts: solid.facts(s) })) }
      const closed = b.parts.map(p => { const q = weld(mesh.bare(mesh.solid(p.node))); return mesh.closed(q.positions, q.indices) })
      for (const c of verify(b.parts, e, closed)) if (!c.ok) bad.push(`${tag}: ${c.text} ${b.parts.map((p, i) => `${p.name} ${e.parts[i].facts.valid} ${e.parts[i].facts.solids} ${e.parts[i].facts.volume.toFixed(2)}/${closed[i].volume.toFixed(2)}${closed[i].ok ? '' : ' ' + closed[i].status}`).join(', ')}`)
    }
  } catch (e) { bad.push(`${tag}: threw ${String((e as Error)?.message ?? e).slice(0, 200)}`) }
  const ms = performance.now() - t; if (ms > slowest) { slowest = ms; which = tag }
  try { mesh.clear(); if (!quick) solid.clear() } catch (e) { bad.push(`${tag}: engine lost, ${e}`); break }
}
console.log(JSON.stringify({ first, kinds, parts, refused, slowest: `${Math.round(slowest)} ms, ${which}`, faults: bad.length }))
for (const b of bad.slice(0, 12)) console.log(b.slice(0, 600))
