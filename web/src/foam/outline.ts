// Outlines made of lines and arcs, for drawing and for editing their points.
import type { FoamItem, Form, Outline, P2, P3, Rect } from '../engine/types.ts'

export const pieces = (o: Outline) => o.map((v, i) => ({ a: [v[0], v[1]] as P2, b: [o[(i + 1) % o.length][0], o[(i + 1) % o.length][1]] as P2, k: v[2] }))
/** Center and radius of an arc. */
export function circle(a: P2, b: P2, k: number): { c: P2; r: number } {
  const m = (1 - k * k) / (4 * k), dx = b[0] - a[0], dy = b[1] - a[1]
  return { c: [(a[0] + b[0]) / 2 - dy * m, (a[1] + b[1]) / 2 + dx * m], r: Math.hypot(dx, dy) * (1 + k * k) / (4 * Math.abs(k)) }
}
export const middle = (a: P2, b: P2, k: number): P2 => [(a[0] + b[0]) / 2 + k * (b[1] - a[1]) / 2, (a[1] + b[1]) / 2 - k * (b[0] - a[0]) / 2]

const f = (v: number) => +v.toFixed(3)
/** SVG for one piece, going on from where the last one ended. */
const step = (a: P2, b: P2, k: number, top: number) => { if (Math.abs(k) < 1e-6) return `L${f(b[0])} ${f(top - b[1])}`; const r = f(circle(a, b, k).r); return `A${r} ${r} 0 ${+(Math.abs(k) > 1)} ${+(k < 0)} ${f(b[0])} ${f(top - b[1])}` }
/** SVG path. `top` turns y around, because a page counts down and a board counts back. */
export const path = (o: Outline, top: number) => o.length ? `M${f(o[0][0])} ${f(top - o[0][1])}${pieces(o).map(({ a, b, k }) => step(a, b, k, top)).join('')}Z` : ''
/** One side on its own. */
export const sidePath = (a: P2, b: P2, k: number, top: number) => `M${f(a[0])} ${f(top - a[1])}${step(a, b, k, top)}`

export function bounds(o: Outline): Rect {
  const r: Rect = [Infinity, Infinity, -Infinity, -Infinity], add = (p: P2) => { r[0] = Math.min(r[0], p[0]); r[1] = Math.min(r[1], p[1]); r[2] = Math.max(r[2], p[0]); r[3] = Math.max(r[3], p[1]) }
  for (const { a, b, k } of pieces(o)) {
    add(a)
    if (Math.abs(k) < 1e-6) continue
    const { c, r: q } = circle(a, b, k), from = Math.atan2(a[1] - c[1], a[0] - c[0]), sweep = 4 * Math.atan(k), T = 2 * Math.PI
    for (let i = 0; i < 4; i++) { const t = i * Math.PI / 2, on = (((sweep > 0 ? t - from : from - t) % T) + T) % T; if (on < Math.abs(sweep)) add([c[0] + q * Math.cos(t), c[1] + q * Math.sin(t)]) }
  }
  return r
}

/** Corners only, with arcs cut into short lines. */
export const flatten = (o: Outline, n = 16): P2[] => pieces(o).flatMap(({ a, b, k }) => {
  if (Math.abs(k) < 1e-6) return [a]
  const { c, r } = circle(a, b, k), from = Math.atan2(a[1] - c[1], a[0] - c[0]), sweep = 4 * Math.atan(k)
  return Array.from({ length: n }, (_, i): P2 => [c[0] + r * Math.cos(from + sweep * i / n), c[1] + r * Math.sin(from + sweep * i / n)])
})

/** The bulge of the arc from a to b that passes through p. */
export function through(a: P2, b: P2, p: P2): number {
  const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1e-9, u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l], dx = p[0] - a[0], dy = p[1] - a[1], t = dx * u[0] + dy * u[1], s = dx * u[1] - dy * u[0]
  if (Math.abs(s) < l * 0.004) return 0
  const k = Math.tan((Math.atan2(Math.abs(s), t) + Math.atan2(Math.abs(s), l - t)) / 2) * Math.sign(s)
  return Math.max(-4, Math.min(4, k))
}
/** Adds a point where a piece passes closest to p, without changing the shape. */
export function split(o: Outline, i: number, p: P2): Outline {
  const { a, b, k } = pieces(o)[i]
  let at: P2, k1 = 0, k2 = 0
  if (Math.abs(k) < 1e-6) { const l = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2 || 1, t = Math.max(0.05, Math.min(0.95, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / l)); at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }
  else {
    const { c, r } = circle(a, b, k), from = Math.atan2(a[1] - c[1], a[0] - c[0]), sweep = 4 * Math.atan(k), T = 2 * Math.PI, along = (((Math.atan2(p[1] - c[1], p[0] - c[0]) - from) * Math.sign(k)) % T + T) % T
    const f = along > Math.abs(sweep) ? 0.5 : Math.max(0.05, Math.min(0.95, along / Math.abs(sweep))), t = from + sweep * f
    at = [c[0] + r * Math.cos(t), c[1] + r * Math.sin(t)]; k1 = Math.tan(sweep * f / 4); k2 = Math.tan(sweep * (1 - f) / 4)
  }
  return [...o.slice(0, i), [a[0], a[1], k1], [at[0], at[1], k2], ...o.slice(i + 1)]
}
/** Takes a point out. The arc that takes its place still passes through where it was, but only between two real curves. */
export function without(o: Outline, i: number): Outline {
  if (o.length < 4) return o
  const n = o.length, p = (i + n - 1) % n, q = (i + 1) % n, bent = Math.abs(o[p][2]) > 0.06 && Math.abs(o[i][2]) > 0.06
  const k = bent ? through([o[p][0], o[p][1]], [o[q][0], o[q][1]], [o[i][0], o[i][1]]) : 0
  return o.map((v, j): P3 => j === p ? [v[0], v[1], k] : v).filter((_, j) => j !== i)
}

type Pose = Pick<FoamItem, 'x' | 'y' | 'turn' | 'flip'>
/** From the tool's own zero to the board. */
export function out(i: Pose, p: P2): P2 { const t = i.turn * Math.PI / 180, x = i.flip ? -p[0] : p[0]; return [i.x + x * Math.cos(t) - p[1] * Math.sin(t), i.y + x * Math.sin(t) + p[1] * Math.cos(t)] }
/** And back. */
export function own(i: Pose, p: P2): P2 { const t = i.turn * Math.PI / 180, dx = p[0] - i.x, dy = p[1] - i.y, x = dx * Math.cos(t) + dy * Math.sin(t); return [i.flip ? -x : x, dy * Math.cos(t) - dx * Math.sin(t)] }

/** The same shapes the core makes. */
export function formed(f: Form): Outline {
  const x = f.w / 2, y = f.l / 2
  if (f.kind === 'round') return [[-x, 0, 1], [x, 0, 1]]
  if (f.kind === 'slot') return f.l - f.w < 0.02 ? [[-Math.max(x, y), 0, 1], [Math.max(x, y), 0, 1]] : [[-x, x - y, 1], [x, x - y, 0], [x, y - x, 1], [-x, y - x, 0]]
  const r = Math.max(0, Math.min(f.r, Math.min(x, y) - 0.005)), k = Math.tan(Math.PI / 8)
  return r < 0.01 ? [[-x, -y, 0], [x, -y, 0], [x, y, 0], [-x, y, 0]] : [[r - x, -y, 0], [x - r, -y, k], [x, r - y, 0], [x, y - r, k], [x - r, y, 0], [r - x, y, k], [-x, y - r, 0], [-x, r - y, k]]
}
export const shapeOf = (t: { form: Form | null; outline: Outline }): Outline => t.form ? formed(t.form) : t.outline
