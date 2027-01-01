// Fills random drawers the way the screen does, then checks the real shapes:
// nothing may touch anything else, and every plate piece must be printable.
// Usage: node scripts/drawers.ts <first seed> <count> [seconds]
import type { Manifold } from 'manifold-3d'
import type { Exported } from '../src/engine/exact.worker.ts'
import { verify, weld } from '../src/engine/files.ts'
import type { Bin, Drawer, Output, Rect } from '../src/engine/types.ts'
import { add, alter, blocks, closeGaps, made, newId, outline, pullRack, rebase, redraw, regrid, reshape, spin, spread, type Project } from '../src/state.ts'
import { engines } from './engines.ts'
import { dice, random } from './random.ts'

const [first, count, limit] = [+process.argv[2] || 1, +process.argv[3] || 20, (+process.argv[4] || 45) * 1000]
const { core, mesh, solid } = await engines(), { bin, rack, drawer } = core.defaults(), sets = core.tools()
const bad: string[] = [], began = performance.now(), tally = { drawers: 0, organizers: 0, pairs: 0, plates: 0, moves: 0, stretches: 0, freeBins: 0, closed: 0, arranged: 0, edited: 0, refused: 0, holders: 0, holdersRefused: 0, toWall: 0, resized: 0, overlapsFound: 0 }

for (let seed = first; seed < first + count && performance.now() - began < limit; seed++) {
  const r = dice(seed * 7919), num = (a: number, b: number) => +(a + r() * (b - a)).toFixed(2), int = (a: number, b: number) => a + Math.floor(r() * (b - a + 1)), yes = (p = 0.5) => r() < p
  const one = <T,>(l: readonly T[]) => l[int(0, l.length - 1)], say = (t: string) => bad.push(`${seed}: ${t}`)
  const some = (): Drawer => ({
    ...drawer, width: num(150, 700), depth: num(150, 550), height: num(40, 160), corner: yes(0.3) ? num(1, 25) : 0, gap: num(0, 2), grid: yes(0.85), style: one(['open', 'floor', 'magnets']),
    pitch: yes(0.9) ? 42 : num(36, 60), half: yes(0.4), cols: yes(0.2) ? int(1, 8) : 0, rows: yes(0.2) ? int(1, 8) : 0, align_x: one(['left', 'center', 'right']), align_y: one(['front', 'center', 'back']), fill: yes(), magnet_h: num(1, 3), screws: yes(0.3), under: seed % 3 === 0,
  })
  try {
    let p = { kind: 'drawer', bin, socket: rack, wrench: rack, collet: rack, cutter: rack, hand: rack, slant: rack, rail: rack, steps: rack, unit: 'mm', printer: [256, 256, 256], drawer: some(), items: [], drawers: [], at: '', editing: null, foam: core.defaults().foam, box: core.defaults().box } as Project
    for (let k = 0, n = int(2, 7); k < n; k++) {
      const d = random(seed * 50 + k, bin, rack, sets)
      if (typeof made(core, d) !== 'string') p = add(core, p, d)?.p ?? p
    }
    if (yes(0.3)) p = redraw(core, p, some())
    for (const i of p.items) if (yes(0.4)) { // Drag it somewhere, as a hand would.
      const all = blocks(core, p), b = all.find(b => b.id === i.id)
      if (!b) continue
      const s = core.snap(p.drawer, all, { ...b, x: b.x + num(-200, 200), y: b.y + num(-200, 200) })
      p = { ...p, items: p.items.map(o => o.id === i.id ? { ...o, x: s.x, y: s.y } : o) }; tally.moves++
      if (yes(0.3)) p = spin(core, p, i.id)
    }
    const add2 = (list: { w: number; d: number; x: number; y: number }[], grid: boolean) => { p = { ...p, items: [...p.items, ...list.map(b => ({ id: newId(), x: b.x, y: b.y, turn: 0, design: { kind: 'bin' as const, ...bin, ...(grid ? { nx: b.w, ny: b.d, base: { ...bin.base, pitch: p.drawer.pitch } } : { width: b.w, depth: b.d, custom_height: true, height: 30, lip: 'none', tab: 'none', scoop: false, base: { ...bin.base, kind: 'flat' } }), cols: [1], rows: [1], labels: [] } as { kind: 'bin' } & Bin }))] } }
    const before = p.items.length
    if (yes(0.6)) add2(core.fill(p.drawer, blocks(core, p), [int(1, 4), int(1, 4)], 0.5), true)
    if (yes(0.6)) add2(core.trays(p.drawer, blocks(core, p), 250), false)
    if (yes(0.35)) p = regrid(core, p, !p.drawer.grid)
    const wide = (b: Rect, x = b[0], y = b[1]) => ({ w: b[2] - x, d: b[3] - y, x, y })
    if (!core.plan(p.drawer, []).plate) { const l = core.cover(p.drawer, blocks(core, p), [num(40, 200), num(40, 200)], [256, 256]); add2(l.map(b => wide(b)), false); tally.freeBins += l.length }
    const bins = p.items.filter(i => i.design.kind === 'bin')
    for (let k = 0; bins.length && k < 12; k++) { // Pull some sides about.
      const all = blocks(core, p), b = all.find(b => b.id === one(bins).id)
      if (!b) continue
      const moved = core.stretch(p.drawer, all, { id: b.id, to: outline(b).map(v => v + num(-90, 90)) as Rect, sides: [yes(), yes(), yes(), yes()], link: yes(0.7), step: yes() ? 1 : 1.5875 })
      const next = reshape(core, p.drawer, p.items, moved)
      if (next.every(i => typeof made(core, i.design) !== 'string')) { // The screen refuses the rest.
        p = { ...p, items: next }; tally.stretches++
        const after = blocks(core, p)
        for (const m of moved) { const o = outline(after.find(b => b.id === m.id)!); if (m.at.some((v, n) => Math.abs(v - o[n]) > 0.01)) say(`a resized bin came out ${o} instead of ${m.at}`) }
      }
    }
    // Bins put into open places start out without any problem.
    const fresh = new Set(p.items.slice(before).map(i => i.id))
    for (const t of core.plan(p.drawer, blocks(core, p)).troubles) if (fresh.has(t.id) && !/too tall|round corner/.test(t.text)) say(`a filled-in bin has a problem: ${t.text}`)
    const good = () => { const all = blocks(core, p); return core.plan(p.drawer, all).troubles.filter(t => !/too tall|round corner/.test(t.text)).length }
    for (let k = 0; p.items.length && k < 10; k++) { // Move whole organizers, with the rest making room.
      const all = blocks(core, p), b = all[int(0, all.length - 1)], far = yes() ? 60 : 500, was = good()
      if (!b) continue
      const a = core.arrange(p.drawer, all, b.id, [num(-far, far), num(-far, far)], yes(0.85)), next = reshape(core, p.drawer, p.items, a.moved)
      if (!a.ok || !next.every(i => typeof made(core, i.design) !== 'string')) continue
      p = { ...p, items: next }; tally.arranged++
      const after = blocks(core, p)
      for (const m of a.moved) { const o = outline(after.find(b => b.id === m.id)!); if (m.at.some((v, n) => Math.abs(v - o[n]) > 0.01)) say(`a moved ${b.name} came out ${o} instead of ${m.at}`) }
      // On its own, one may be put under a neighbor's tools. The app points that out.
      if (good() > was && a.moved.length > 1) say(`moving ${b.name} made a new problem`)
    }
    for (let k = 0; k < 10; k++) { // Edit one bin on its own. Nothing else may change.
      const i = one(p.items), b = i?.design.kind === 'bin' ? i.design : null
      if (!b) continue
      const g = b.base.kind === 'grid', size = (n: number) => g ? Math.max(1, n + int(-2, 2)) : Math.max(20, n + num(-60, 60))
      const next = one<() => Bin>([
        () => g ? { ...b, nx: size(b.nx) } : { ...b, width: size(b.width) }, () => g ? { ...b, ny: size(b.ny) } : { ...b, depth: size(b.depth) },
        () => ({ ...b, cols: Array(int(1, 5)).fill(1), rows: Array(int(1, 3)).fill(1) }), () => ({ ...b, custom_height: true, height: num(8, 90) }), () => ({ ...b, scoop: yes(), tab: one(['none', 'full', 'left']) }),
        () => ({ ...b, wall: num(0.8, 2.4), corner: num(0.5, 3.5) }), () => rebase(b, { ...b.base, kind: g ? 'flat' : 'grid' }), () => rebase(b, { ...b.base, half: !b.base.half }),
      ])()
      const was = blocks(core, p), r = alter(core, p, i.id, { ...next, kind: 'bin' }, [yes(), yes()]), touch = (l: typeof was) => { const m = l.find(o => o.id === i.id); if (!m) return 99; const a = outline(m); return l.filter(o => { const c = outline(o); return o !== m && a[0] < c[2] - 0.02 && c[0] < a[2] - 0.02 && a[1] < c[3] - 0.02 && c[1] < a[3] - 0.02 }).length }
      if (r.p === p) { tally.refused++; continue }
      if (r.p.items.some((o, n) => o.id !== i.id && o !== p.items[n])) say('editing one bin changed another')
      if (touch(blocks(core, r.p)) > touch(was)) say(`editing a bin put it on a neighbor: ${JSON.stringify(b)} to ${JSON.stringify(next)}`.slice(0, 200))
      p = r.p; tally.edited++
    }
    for (let k = 0; k < 4; k++) { // Pull a tool holder to size, or grow it. Its neighbors stay put and stay clear.
      const i = one(p.items.filter(i => i.design.kind !== 'bin')), was = blocks(core, p), b = i && was.find(b => b.id === i.id)
      if (!i || !b) continue
      const room = core.grow(p.drawer, was, i.id), s = int(0, 3), sides = [0, 1, 2, 3].map(n => n === s) as [boolean, boolean, boolean, boolean]
      const r = room && yes(0.4) ? spread(core, p, i.id, room) : pullRack(core, p, i.id, sides, num(-70, 70), num(-70, 70), 1)
      if (r.p === p) { tally.holdersRefused++; continue }
      const now = blocks(core, r.p), me = now.find(o => o.id === i.id)
      if (!me) { say('a resized holder can no longer be built'); break }
      const touch = (l: typeof was, m: Rect) => l.filter(o => { const c = outline(o); return o.id !== i.id && m[0] < c[2] - 0.02 && c[0] < m[2] - 0.02 && m[1] < c[3] - 0.02 && c[1] < m[3] - 0.02 }).length
      if (r.p.items.some((o, n) => o.id !== i.id && o !== p.items[n])) say('resizing a holder changed something else')
      if (touch(now, outline(me)) > touch(was, outline(b))) say('resizing a holder put it on a neighbor')
      p = r.p; tally.holders++
    }
    if (yes(0.4)) { const n = closeGaps(core, p, [256, 256]); if (n !== p) tally.closed++; p = n }
    if (yes(0.3)) { // Another drawer size, which may be too small for everything.
      const was = p.items.length, small = good(), d = { ...p.drawer, width: Math.max(50, p.drawer.width + num(-30, 120)), depth: Math.max(50, p.drawer.depth + num(-30, 120)) }
      const n = redraw(core, p, d)
      if (n.items.length !== was) say('resizing the drawer lost something')
      if (d.width >= p.drawer.width && d.depth >= p.drawer.depth && !small && !(core.plan(d, []).plate && blocks(core, p).some(b => !b.grid))) { p = n; if (good()) say(`a bigger drawer made a new problem: ${core.plan(p.drawer, blocks(core, p)).troubles.map(t => t.text).filter(t => !/too tall|round corner/.test(t))[0]}`) }
      tally.resized++
    }
    tally.toWall += p.items.filter(i => i.design.base.over.some(v => v > 0)).length

    // One name each, so a warning can only be about one pair.
    p = { ...p, items: p.items.map((i, k) => ({ ...i, name: `#${k}` })) }
    const D = p.drawer, spots = blocks(core, p), plan = core.plan(D, spots), { pieces } = core.plates(D, [256, 256])
    if (spots.length !== p.items.length) say('an organizer can no longer be built')

    // Real plate pieces, in place.
    const box = (m: Manifold) => { const b = m.boundingBox(); return [b.min[0], b.min[1], b.max[0], b.max[1]] as Rect }
    const near = (a: Rect, b: Rect) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    const plates = pieces.flatMap(x => {
      const node = x.parts[0].node, m = mesh.solid(node), s = solid.build(node), { text, back } = solid.step([s]), w = weld(mesh.bare(m)), e: Exported = { step: text, back, parts: [{ facts: solid.facts(s) }] }
      for (const c of verify(x.parts, e, [mesh.closed(w.positions, w.indices)])) if (!c.ok) say(`plate ${x.size.map(v => v.toFixed(1))}: ${c.text}`)
      if (Math.max(x.size[0], x.size[1]) > 256.01) say(`plate piece ${x.size} is bigger than the bed`)
      tally.plates++
      return x.at.map(a => m.rotate([0, 0, a.turn * 90]).translate(a.x + (a.turn % 2 ? x.size[1] : x.size[0]) / 2, a.y + (a.turn % 2 ? x.size[0] : x.size[1]) / 2, 0))
    })
    plates.forEach((a, i) => { const b = box(a); if (b[0] < -0.01 || b[1] < -0.01 || b[2] > D.width + 0.01 || b[3] > D.depth + 0.01) say('a plate piece goes through the drawer wall'); for (const o of plates.slice(i + 1)) if (near(b, box(o)) && mesh.overlap(a, o) > 0.01) say('two plate pieces overlap') })

    // Real organizers and their tools, in place.
    const stood = p.items.map((i, k) => {
      const o = made(core, i.design) as Output, b = spots[k], z = plan.plate && b.grid ? plan.floor : 0, [w, d] = i.turn % 2 ? [b.d, b.w] : [b.w, b.d]
      const put = (m: Manifold) => m.rotate([0, 0, i.turn * 90]).translate(i.x + w / 2, i.y + d / 2, z)
      // Loose lids and dividers live inside the bin's outline, so the body is enough.
      const body = put(mesh.solid(o.parts[0].node)), raw = [...o.parts, ...o.refs].map(q => mesh.solid(q.node).boundingBox())
      const reach = [Math.min(...raw.map(q => q.min[0])), Math.min(...raw.map(q => q.min[1])), Math.max(...raw.map(q => q.max[0])), Math.max(...raw.map(q => q.max[1]))], top = Math.max(...raw.map(q => q.max[2]))
      reach.forEach((v, n) => { const out = n < 2 ? o.reach[n] - v : v - o.reach[n]; if (out > 0.05 || out < -4) say(`${b.name}: side ${n} really reaches ${v.toFixed(2)} but says ${o.reach[n].toFixed(2)}`) })
      if (top > o.top + 0.05 || top < o.top - 3) say(`${b.name}: really ${top.toFixed(2)} tall but says ${o.top.toFixed(2)}`)
      return { b, body, tools: o.refs.map(q => put(mesh.solid(q.node))), flagged: new Set(plan.troubles.filter(t => t.id === b.id).map(t => t.text)) }
    })
    stood.forEach((a, i) => {
      const flags = [...a.flagged].join()
      if (!/flat bottom|line up|made for|outside|too tight/.test(flags)) for (const q of plates) if (near(box(a.body), box(q))) { const v = mesh.overlap(a.body, q); if (v > 0.05) say(`${a.b.name} cuts ${v.toFixed(2)} mm3 into the plate`) }
      // The planner counts 0.01 mm as rounding and not a clash (`hits` in drawer.rs).
      for (const o of stood.slice(i + 1)) {
        const said = [...a.flagged].some(t => o.flagged.has(t))
        const [x, y] = [[a.body, ...a.tools], [o.body, ...o.tools]]
        if (said) { tally.overlapsFound++; continue }
        for (const m of x) for (const n of y) if (near(box(m), box(n))) { tally.pairs++; const v = mesh.overlap(m, n), c = v > 0.01 && m.intersect(n).boundingBox(); if (c && Math.min(c.max[0] - c.min[0], c.max[1] - c.min[1]) > 0.0101) say(`${a.b.name} and ${o.b.name} touch by ${v.toFixed(2)} mm3 with no warning`) }
      }
    })
    tally.drawers++; tally.organizers += p.items.length
  } catch (e) { say(`threw ${String((e as Error)?.stack ?? e).slice(0, 300)}`) }
  try { mesh.clear(); solid.clear() } catch (e) { say(`engine lost, ${e}`); break }
}
console.log(JSON.stringify({ tally, bad }))
