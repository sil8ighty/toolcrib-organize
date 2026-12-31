// Random textured cases: the pattern goes all the way round with no bare
// stretch, carries on across the lid, and covers the top.
// node scripts/wrap.ts <first seed> <seconds>
import type { Manifold } from 'manifold-3d'
import type { Boxed, OutlineKind, Texture } from '../src/engine/types.ts'
import { engines } from './engines.ts'
import { dice } from './random.ts'

const first = +(process.argv[2] ?? 1), limit = +(process.argv[3] ?? 40) * 1000
const { core, mesh } = await engines(false), box = core.defaults().box, bad: string[] = [], t0 = performance.now()
type P = [number, number]
/** Whether a point is inside loops, going by how often a line from it crosses them. */
const inside = (loops: P[][], [x, y]: P) => {
  let odd = false
  for (const l of loops) for (let i = 0, j = l.length - 1; i < l.length; j = i++) { const [a, b] = [l[i], l[j]]; if (a[1] > y !== b[1] > y && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]) odd = !odd }
  return odd
}
const area = (l: P[][]) => Math.abs(l.reduce((t, a) => t + a.reduce((v, [x, y], i) => { const b = a[(i + 1) % a.length]; return v + x * b[1] - b[0] * y }, 0) / 2, 0))
const cut = (m: Manifold, z: number) => { const c = m.slice(z), p = c.toPolygons() as P[][]; c.delete(); return p }
/** Points this far apart along the outside, a little way in. */
const lap = (m: Manifold, z: number, deep: number, step: number) => {
  const c = m.slice(z), o = c.offset(-deep, 'Round'), l = (o.toPolygons() as P[][]).reduce((a, b) => area([a]) > area([b]) ? a : b), out: P[] = []
  let left = 0
  l.forEach((a, i) => { const b = l[(i + 1) % l.length], d = Math.hypot(b[0] - a[0], b[1] - a[1]); for (; left < d; left += step) out.push([a[0] + (b[0] - a[0]) * left / d, a[1] + (b[1] - a[1]) * left / d]); left -= d })
  c.delete(); o.delete()
  return out
}
let n = 0, seam = 1, lined = 0
for (let seed = first; performance.now() - t0 < limit; seed++) {
  const r = dice(seed + 7e6), num = (a: number, b: number) => +(a + r() * (b - a)).toFixed(2), some = <T,>(l: T[]) => l[Math.floor(r() * l.length)]
  const outline = some<OutlineKind>(['rect', 'rect', 'hexagon', 'octagon', 'half', 'round', 'oval']), texture: Texture = { kind: some(core.samples().textures.map(t => t.id).filter(t => t !== 'none')), size: num(4, 14), depth: 0.5 }
  const k: Boxed['case'] = { ...box.case, outline, width: num(80, 220), depth: num(70, 180), base: num(48, 70), lid: num(14, 40), corner: num(1, 30), texture }, split = k.floor + k.base
  const make = (texture: Texture, up = 0, lid_look: Texture | null = null) => core.build({ ...box, kind: 'box', shape: 'case', case: { ...k, texture, lid_look, base: k.base + up, lid: k.lid - up } })
  try {
    const o = make(texture), [base, lid] = o.parts.map(p => mesh.solid(p.node)), [bare, over] = make({ ...texture, kind: 'none' }).parts.map(p => mesh.solid(p.node))
    const s = Math.max(texture.size, ...o.notes.map(t => +(/repeats every ([\d.]+) mm/.exec(t.text)?.[1] ?? 0)))
    const say = (t: string) => bad.push(`${seed} ${outline} ${texture.kind} ${s}: ${t}`)
    // Under the latches, all the way round: both raised and cut within reach of every point.
    const step = 0.5, zs: number[] = []; for (let z = 4; z < split - 23; z += 0.7) zs.push(z)
    const at = lap(bare, 4, 0.2, step), rows = zs.map(z => { const p = cut(base, z); return at.map(q => inside(p, q)) }), wide = Math.ceil(1.2 * s / step)
    const both = at.map((_, i) => rows.some(q => q[i]) && rows.some(q => !q[i])), near = (i: number, l: boolean[]) => Array.from({ length: 2 * wide + 1 }, (_, j) => l[(i + j - wide + l.length) % l.length])
    // Ribs are the same all the way up, so there it has to change along the wall.
    const gap = at.findIndex((_, i) => texture.kind === 'ribs' ? new Set(near(i, rows[0])).size < 2 : !near(i, both).some(Boolean))
    if (gap >= 0) say(`bare at ${at[gap].map(v => v.toFixed(0))}, on the way round`)
    // The seam a little higher up changes nothing: at one height the lid of one
    // case has the same pattern as the base of the other. Right at the seam it
    // may differ, since slivers too thin to print are left out there.
    const up = make(texture, 2), repeats = (n: { text: string }[]) => n.find(t => /repeats every/.test(t.text))?.text
    if (repeats(up.notes) === repeats(o.notes)) {
      const z = split + 1, [p, q, u] = [cut(lid, z), cut(mesh.solid(up.parts[0].node), z), cut(over, z)], c = at.filter(a => inside(u, a))
      const same = c.filter(a => inside(p, a) === inside(q, a)).length / c.length; seam = Math.min(seam, same); lined++
      if (same < 0.97) say(`only ${(same * 100).toFixed(0)}% lines up across the lid`)
    }
    if (texture.kind !== 'bands') { const p = cut(base, split - 0.05); if (at.every(a => inside(p, a))) say('plain at the seam') }
    const h = split + k.lid + k.floor, stands = area(cut(lid, h - 0.25)) / area(cut(over, h - 0.25))
    if (stands > 0.93 || stands < 0.15) say(`${(stands * 100).toFixed(0)}% of the top stands`)
    // Each part on its own: the plain one is just as it is without any texture.
    const none: Texture = { ...texture, kind: 'none' }, [lidOnly, baseOnly] = [make(none, 0, texture), make(texture, 0, none)].map(o => o.parts.map(p => mesh.solid(p.node).volume())), same = (a: number, b: number) => Math.abs(a - b) < 0.01
    if (!same(lidOnly[0], bare.volume()) || !same(baseOnly[1], over.volume())) say('a part without a texture has one')
    if (lidOnly[1] > over.volume() - 50 || baseOnly[0] > bare.volume() - 50) say('a part has lost its own texture')
    n++
  } catch (e) { if (!/too narrow|must be at least/.test(String(e))) bad.push(`${seed} ${outline} ${texture.kind}: ${String(e).slice(0, 200)}`) }
  mesh.clear()
}
console.log(`RESULT ${n} cases, ${(seam * 100).toFixed(1)}% or more lines up across the lid in ${lined}, ${bad.length} faults`)
for (const b of bad.slice(0, 14)) console.log('FAULT ' + b)
