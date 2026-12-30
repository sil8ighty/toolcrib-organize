// Changes to a foam board, each giving back a new one.
import type { Core } from '../engine/core.ts'
import type { Board, Foam, FoamItem, FoamLabel, FoamTool, Form, P2, Rect } from '../engine/types.ts'
import { bounds, shapeOf } from './outline.ts'

export const newId = () => crypto.randomUUID?.() ?? Math.random().toString(36).slice(2) + Date.now().toString(36)
export const floorOf = (f: Foam) => f.make === 'print' ? 1 : 5
/** As deep as the tool is thick, as long as enough foam is left under it. */
export const depthFor = (f: Foam, thick: number) => +Math.max(2, Math.min(thick || f.h / 2, f.h - floorOf(f))).toFixed(2)
export const itemOf = (f: Foam, t: FoamTool, at: P2 = [f.w / 2, f.d / 2]): FoamItem => ({ id: newId(), tool: t.id, x: at[0], y: at[1], turn: 0, flip: false, depth: depthFor(f, t.thick), clear: t.form ? 0 : f.fit ?? (f.make === 'print' ? 0.5 : 1), grip: 'none', grip_d: 25, grip_at: 0.5 })
export const measure = (t: FoamTool): P2 => { const b = bounds(shapeOf(t)); return [b[2] - b[0], b[3] - b[1]] }

export const change = (f: Foam, ids: string[], c: Partial<FoamItem>): Foam => ({ ...f, items: f.items.map(i => ids.includes(i.id) ? { ...i, ...c } : i) })
export const retool = (f: Foam, id: string, c: Partial<FoamTool>): Foam => ({ ...f, tools: f.tools.map(t => t.id === id ? { ...t, ...c } : t) })
export const relabel = (f: Foam, id: string, c: Partial<FoamLabel>): Foam => ({ ...f, labels: f.labels.map(l => l.id === id ? { ...l, ...c } : l) })

/** Puts one more pocket in the first open place, or in the middle when there is none. */
export function drop(core: Core, f: Foam, t: FoamTool): { foam: Foam; id: string; full: boolean } {
  const i = itemOf(f, t); let at: number[] | null = null
  const g = f.tools.some(o => o.id === t.id) ? f : { ...f, tools: [...f.tools, t] }
  try { at = core.place(g, i) } catch { /* it goes in the middle, with a warning */ }
  return { foam: { ...g, items: [...g.items, at ? { ...i, x: at[0], y: at[1], turn: at[2] } : i] }, id: i.id, full: !at }
}
export function shape(kind: Form['kind'], n: number): FoamTool {
  const f: Form = kind === 'rect' ? { kind, w: 60, l: 100, r: 5 } : kind === 'round' ? { kind, w: 40, l: 40, r: 0 } : { kind, w: 25, l: 80, r: 0 }
  return { id: newId(), name: `${{ rect: 'Box', round: 'Circle', slot: 'Slot' }[kind]} ${n}`, outline: [], form: f, thick: 0 }
}
/** Takes pockets and labels away. A plain shape nobody uses anymore goes with them. */
export function remove(f: Foam, ids: string[]): Foam {
  const items = f.items.filter(i => !ids.includes(i.id)), labels = f.labels.filter(l => !ids.includes(l.id) && !(l.of && ids.includes(l.of)))
  return { ...f, items, labels, tools: f.tools.filter(t => !t.form || items.some(i => i.tool === t.id)) }
}
export function copy(f: Foam, ids: string[]): { foam: Foam; ids: string[] } {
  const by = 12, items = f.items.filter(i => ids.includes(i.id)).map(i => ({ was: i.id, i: { ...i, id: newId(), x: i.x + by, y: i.y - by } }))
  const labels = f.labels.filter(l => l.of ? ids.includes(l.of) : ids.includes(l.id)).map(l => ({ ...l, id: newId(), ...(l.of ? { of: items.find(i => i.was === l.of)!.i.id } : { x: l.x + by, y: l.y - by }) }))
  return { foam: { ...f, items: [...f.items, ...items.map(i => i.i)], labels: [...f.labels, ...labels] }, ids: [...items.map(i => i.i.id), ...labels.filter(l => !l.of).map(l => l.id)] }
}
/** Moves pockets and labels. A label moves by itself only when its pocket stays. */
export const shift = (f: Foam, ids: string[], dx: number, dy: number): Foam => ({ ...f, items: f.items.map(i => ids.includes(i.id) ? { ...i, x: i.x + dx, y: i.y + dy } : i), labels: f.labels.map(l => ids.includes(l.id) && !(l.of && ids.includes(l.of)) ? { ...l, x: l.x + dx, y: l.y + dy } : l) })
/** Turns pockets around their common middle. */
export function turned(f: Foam, b: Board, ids: string[], deg: number): Foam {
  const all = around(b, ids); if (!all) return f
  const one = ids.length === 1, c = [(all[0] + all[2]) / 2, (all[1] + all[3]) / 2], t = deg * Math.PI / 180
  return { ...f, items: f.items.map(i => { if (!ids.includes(i.id)) return i; const x = i.x - c[0], y = i.y - c[1]; return { ...i, turn: +(((i.turn + deg) % 360 + 360) % 360).toFixed(3), ...(one ? {} : { x: c[0] + x * Math.cos(t) - y * Math.sin(t), y: c[1] + x * Math.sin(t) + y * Math.cos(t) }) } }), labels: f.labels.map(l => ids.includes(l.id) ? { ...l, turn: +(((l.turn + deg) % 360 + 360) % 360).toFixed(3) } : l) }
}

export const boxOf = (b: Board, id: string): Rect | null => { const c = b.cuts.find(c => c.id === id); if (c) return c.bounds; const l = b.labels.find(l => l.id === id); if (!l) return null; const [x, y, w, h, t] = l.room, s = Math.abs(Math.sin(t * Math.PI / 180)), k = Math.abs(Math.cos(t * Math.PI / 180)), a = (w * k + h * s) / 2, d = (w * s + h * k) / 2; return [x - a, y - d, x + a, y + d] }
export const around = (b: Board, ids: string[]): Rect | null => ids.map(i => boxOf(b, i)).filter(r => !!r).reduce<Rect | null>((a, r) => a ? [Math.min(a[0], r[0]), Math.min(a[1], r[1]), Math.max(a[2], r[2]), Math.max(a[3], r[3])] : r, null)

/** Lines a dragged group up with the others, the middle and the margins. Gives the extra move and the lines to show. */
export function align(f: Foam, b: Board, ids: string[], box: Rect, near: number): { by: P2; lines: { k: 0 | 1; at: number }[] } {
  const by: P2 = [0, 0], lines: { k: 0 | 1; at: number }[] = [], rest = b.cuts.filter(c => !ids.includes(c.id)).map(c => c.bounds)
  for (const k of [0, 1] as const) {
    const size = k ? f.d : f.w, own = [box[k], (box[k] + box[k + 2]) / 2, box[k + 2]]
    let best = near, at = 0
    const test = (v: number, n: number) => { const d = v - own[n]; if (Math.abs(d) < best) { best = Math.abs(d); by[k] = d; at = v } }
    test(size / 2, 1); test(b.web, 0); test(size - b.web, 2)
    for (const r of rest) { test(r[k], 0); test((r[k] + r[k + 2]) / 2, 1); test(r[k + 2], 2); test(r[k + 2] + b.web, 0); test(r[k] - b.web, 2) }
    if (best < near) lines.push({ k, at })
  }
  return { by, lines }
}
export function lineUp(f: Foam, b: Board, ids: string[], how: 'left' | 'center' | 'right' | 'front' | 'middle' | 'back' | 'across' | 'down'): Foam {
  const all = around(b, ids); if (!all) return f
  const boxes = ids.map(id => ({ id, r: boxOf(b, id)! })).filter(o => o.r), k = ['left', 'center', 'right', 'across'].includes(how) ? 0 : 1, go = new Map<string, number>()
  if (how === 'across' || how === 'down') {
    boxes.sort((p, q) => p.r[k] + p.r[k + 2] - q.r[k] - q.r[k + 2])
    const used = boxes.reduce((s, o) => s + o.r[k + 2] - o.r[k], 0), gap = (all[k + 2] - all[k] - used) / Math.max(1, boxes.length - 1); let at = all[k]
    for (const o of boxes) { go.set(o.id, at - o.r[k]); at += o.r[k + 2] - o.r[k] + gap }
  } else for (const { id, r } of boxes) go.set(id, how === 'left' || how === 'front' ? all[k] - r[k] : how === 'right' || how === 'back' ? all[k + 2] - r[k + 2] : (all[k] + all[k + 2] - r[k] - r[k + 2]) / 2)
  let out = f; for (const [id, d] of go) out = shift(out, [id], k ? 0 : d, k ? d : 0)
  return out
}
