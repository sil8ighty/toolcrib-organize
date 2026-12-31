import type { Base, Bin, Block, Boxed, Cutter, Design, Drawer, Foam, Four, Moved, Output, P4, Rack, Rect, ResolvedRow, Row, Stood, ToolSet } from './engine/types.ts'
import type { Core } from './engine/core.ts'

export type DesignKind = Design['kind']
export type Kind = DesignKind | 'drawer' | 'foam' | 'box'
export type RackKind = 'socket' | 'wrench' | 'collet' | 'cutter' | 'hand' | 'slant' | 'rail' | 'steps'
/** Kinds whose tools go by name, not by size. */
export const byName = (k: RackKind) => k === 'hand' || k === 'slant' || k === 'rail' || k === 'steps'
/** Kinds that can hang on a wall. The others hold tools that stick out too far. */
export const hangs = (k: RackKind) => k !== 'hand' && k !== 'wrench'
export type Unit = 'mm' | 'in'
/** An organizer in the drawer. It keeps its own copy of its design. */
export interface Placed { id: string; name?: string; design: Design; x: number; y: number; turn: number }
export interface Shelf { id: string; name: string; drawer: Drawer; items: Placed[] }
export interface Project {
  kind: Kind; bin: Bin; socket: Rack; wrench: Rack; collet: Rack; cutter: Rack; hand: Rack; slant: Rack; rail: Rack; steps: Rack; unit: Unit; printer: [number, number, number]
  /** The open drawer. `drawers` lists them all, but its copy of the open one is out of date: use `shelves`. */
  drawer: Drawer; items: Placed[]; drawers: Shelf[]; at: string
  /** The foam insert, with its traced tools. */
  foam: Foam
  /** The canister, tip-out bin and case. */
  box: Boxed
  /** The organizer being changed on a design tab, or null for the tab's own design. */
  editing: string | null
}

/** Older collet designs list series such as ER20 where grip sizes belong. */
export const seriesNamed = (r: { sizes: Row[] }) => r.sizes.some(s => /^er/i.test(s.size.trim()))

const strip = <K extends DesignKind>(d: Design) => { const { kind: _, ...rest } = d; return rest as unknown as K extends 'bin' ? Bin : Rack }
export const design = (p: Project, kind: DesignKind = p.kind as DesignKind): Design => {
  const own = p.kind === kind && p.editing ? p.items.find(i => i.id === p.editing) : undefined
  return own?.design ?? (kind === 'bin' ? { kind, ...p.bin } : { kind, ...p[kind] })
}
export const bare = strip

/** Drills named by a number or a letter, and threads such as M6 or 1/4-20, need no unit. */
export const gauge = (size: string) => /^(#|[a-z]$|m\d|[\d-]*\d\/\d+-\d+)/i.test(size.trim())

export const cutters: Record<Cutter, string> = { mill: 'End mills', ball: 'Ball end mills', chamfer: 'Chamfer mills', drill: 'Drills', spot: 'Spot drills', reamer: 'Reamers', tap: 'Taps' }

/** Names an organizer by what is in it. */
export function called(d: Design, unit: Unit): string {
  if (d.kind === 'bin') {
    const l = d.labels.filter(Boolean)
    if (d.tab !== 'none' && l.length) return l.length > 3 ? `${l.slice(0, 2).join(', ')} and ${l.length - 2} more` : l.join(', ')
    if (d.front.trim()) return d.front.trim()
    return d.base.kind === 'grid' ? `Bin ${d.nx} × ${d.ny}` : `Tray ${fmt(d.width, unit, unit === 'in' ? 2 : 0)} × ${fmt(d.depth, unit, unit === 'in' ? 2 : 0)}`
  }
  if (d.kind !== 'wrench' && d.title.trim()) return d.title.trim()
  if (byName(d.kind)) {
    const l = d.sizes.map(s => s.label || s.size), what = { hand: 'Hand tools', slant: 'Slanted rack', rail: 'Tool rail', steps: 'Stepped stand' }[d.kind as 'hand']
    return l.length ? `${what}: ${l.slice(0, 2).join(', ')}${l.length > 2 ? ` and ${l.length - 2} more` : ''}` : what
  }
  const s = d.sizes, tail = seriesNamed(d) || s.length && gauge(s.at(-1)!.size) ? '' : d.system === 'mm' ? ' mm' : ' in'
  return `${d.kind === 'collet' && d.series ? d.series + ' collets' : { socket: 'Sockets', wrench: 'Wrenches', collet: 'Collets', cutter: cutters[d.cutter], hand: '', slant: '', rail: '', steps: '' }[d.kind]} ${s[0]?.size ?? ''}${s.length > 1 ? ` to ${s.at(-1)!.size}` : ''}${tail}`
}

const outputs = new Map<string, Output | string>()
/** Builds a design once, and remembers it. Returns the reason when it can't. */
export function made(core: Core, d: Design): Output | string {
  const key = JSON.stringify(d)
  let o = outputs.get(key)
  if (o === undefined) {
    try { o = core.build(d) } catch (e) { o = (e as Error).message }
    if (outputs.size > 400) outputs.clear()
    outputs.set(key, o)
  }
  return o
}

export function block(core: Core, i: Placed, unit: Unit): Block | null {
  const o = made(core, i.design), b = i.design.base
  if (typeof o === 'string') return null
  return { id: i.id, name: i.name || called(i.design, unit), w: o.size[0], d: o.size[1], top: o.top, reach: o.reach, grid: b.kind === 'grid', half: b.half, soft: i.design.kind === 'bin', pitch: b.pitch, clearance: b.clearance, over: b.over, x: i.x, y: i.y, turn: i.turn }
}
export const blocks = (core: Core, p: Project) => p.items.map(i => block(core, i, p.unit)).filter(b => b !== null)

const none: Rect = [0, 0, 0, 0]
/** How far it reaches past its cells, as it stands in the drawer. */
const overHere = (i: Placed): Rect => i.design.base.kind === 'grid' ? [0, 1, 2, 3].map(k => i.design.base.over[(k + 4 - i.turn) % 4]) as Rect : none
/** Back to whole cells, in the same place. */
function trimmed(i: Placed): Placed {
  const o = overHere(i)
  return o.some(Boolean) ? { ...i, x: i.x + o[0], y: i.y + o[1], design: { ...i.design, base: { ...i.design.base, over: none } } } : i
}
/** Takes these sides on to the drawer wall, where nothing is in the way. */
function toWall(core: Core, p: Project, i: Placed, sides: Four, there: Block[]): Placed {
  const b = sides.some(Boolean) && block(core, i, p.unit)
  if (!b) return i
  const at = core.wall(p.drawer, there, b, sides), next = sized(core, p.drawer, i, at)
  return outline(b).some((v, k) => Math.abs(v - at[k]) > 0.01) && typeof made(core, next.design) !== 'string' ? next : i
}

/** Moves every organizer to the nearest place its feet fit. What touched a wall goes back to it. */
export function settle(core: Core, p: Project, only?: string): Project {
  const all = only ? blocks(core, p).filter(b => b.id !== only) : []
  return { ...p, items: p.items.map(i => {
    if (only && i.id !== only) return i
    const cut = trimmed(i), b = block(core, cut, p.unit)
    if (!b) return i
    const s = core.snap(p.drawer, [], b)
    return toWall(core, p, { ...cut, x: s.x, y: s.y }, overHere(i).map(v => v > 0) as Four, all)
  }) }
}

const cells = (mm: number, b: { pitch: number; clearance: number }) => Math.max(0.5, Math.round((mm + b.clearance) / b.pitch * 2) / 2)
const tidy = (mm: number) => +mm.toFixed(3)

/** The same design with no separate rim, for files that hold one color. */
export const plainRim = (d: Design): Design => ({ ...d, rim_on: false })

/** Puts an organizer on the drawer's grid. A flat bin becomes the whole cells it covers. */
function feet<D extends Design>(d: D, drawer: Pick<Drawer, 'pitch'>, up = false): D {
  const base = { ...d.base, kind: 'grid' as const, pitch: drawer.pitch, over: none }, whole = (mm: number) => { const n = (mm + base.clearance) / base.pitch, half = Math.round(n * 2) / 2; return half >= 0.5 && Math.abs(n - half) < 0.001 ? half : Math.max(1, up ? Math.ceil(n) : Math.floor(n + 0.01)) }
  return d.kind === 'bin' && d.base.kind === 'flat' ? { ...d, nx: whole(d.width), ny: whole(d.depth), base } : { ...d, base }
}
/** Takes the grid feet off and keeps the size. */
function flat<D extends Design>(d: D): D {
  if (d.base.kind === 'flat') return d
  const o = d.base.over, base = { ...d.base, kind: 'flat' as const, over: none }, mm = (n: number, more: number) => tidy(n * base.pitch - base.clearance + more)
  return d.kind === 'bin' ? { ...d, width: mm(d.nx, o[0] + o[2]), depth: mm(d.ny, o[1] + o[3]), lip: 'none', lid: d.lid === 'stack' ? 'flat' : d.lid, base } : { ...d, base, width: under(d.width, base), depth: under(d.depth, base) }
}
/** A size asked of a holder, brought down to the whole cells it filled. */
const under = (mm: number, b: Base) => { const step = b.half ? 0.5 : 1, n = Math.floor((mm + 0.5 + b.clearance) / b.pitch / step + 1e-6) * step; return n > 0 ? tidy(n * b.pitch - b.clearance) : mm }

/** Another underside for a bin, which stays the size it is. */
export function rebase(b: Bin, base: Base): Bin {
  if (base.kind === b.base.kind) return { ...b, base }
  const d = { ...b, kind: 'bin' as const }
  return base.kind === 'flat' ? { ...flat(d), lip: b.lip, lid: b.lid } : feet(d, b.base)
}

export const outline = (b: Block): Rect => { const [w, d] = b.turn % 2 ? [b.d, b.w] : [b.w, b.d]; return [b.x, b.y, b.x + w, b.y + d] }

/** Gives an organizer a new outline in the drawer. Only bins change their own size.
 *  On a baseplate that is whole cells, plus whatever reaches past them to a wall. */
export function sized(core: Core, drawer: Drawer, i: Placed, at: Rect): Placed {
  const d = i.design, base = d.base, moved = { ...i, x: at[0], y: at[1] }
  const on = base.kind === 'grid' && Math.abs(base.pitch - drawer.pitch) < 0.01, whole = on ? core.fit(drawer, at, base.half, base.clearance) : null
  // Half a cell inside the plate needs half-size feet.
  const small = on && !whole && !base.half && d.kind === 'bin' ? core.fit(drawer, at, true, base.clearance) : null, f = whole ?? small
  if (f) {
    const own = { ...base, half: base.half || !!small, over: [0, 1, 2, 3].map(k => tidy(f.over[(k + i.turn) % 4])) as Rect }, [nx, ny] = i.turn % 2 ? [f.cells[1], f.cells[0]] : f.cells
    return { ...moved, design: d.kind === 'bin' ? { ...d, nx, ny, base: own } : { ...d, base: own } }
  }
  if (d.kind !== 'bin') return moved
  const [a, b] = [at[2] - at[0], at[3] - at[1]], [w, h] = i.turn % 2 ? [b, a] : [a, b], nx = cells(w, base), ny = cells(h, base)
  const even = (n: number, mm: number) => Math.abs(n * base.pitch - base.clearance - mm) < 0.02
  return { ...moved, design: base.kind === 'grid' && even(nx, w) && even(ny, h) ? { ...d, nx, ny, base: { ...base, over: none } } : { ...flat(d), width: tidy(w), depth: tidy(h) } }
}
export const reshape = (core: Core, drawer: Drawer, items: Placed[], moved: Moved[]) => items.map(i => { const m = moved.find(m => m.id === i.id); return m ? sized(core, drawer, i, m.at) : i })

/** A bin with another outside height. It stays in 7 mm steps when it was and still can. */
export function taller(core: Core, d: { kind: 'bin' } & Bin, mm: number, tries = 3): { kind: 'bin' } & Bin {
  const o = made(core, d); if (typeof o === 'string') return d
  // A back can be taller than its bin, so closing in on a height takes a few tries.
  if (d.hang !== 'none' && tries > 0) d = taller(core, d, mm, tries - 1)
  const was = tries > 0 && d.hang !== 'none' ? made(core, d) : o; if (typeof was === 'string') return d
  const now = d.custom_height ? d.height : d.units * 7, h = tidy(Math.max(5, now + mm - was.size[2])), units = Math.round(h / 7)
  return !d.custom_height && Math.abs(units * 7 - h) < 0.01 ? { ...d, units } : { ...d, custom_height: true, height: h }
}

/** The same, pulled up or down by hand. */
export function lifted(core: Core, d: { kind: 'bin' } & Bin, by: number, bite: number) {
  const o = made(core, d); if (typeof o === 'string') return d
  const now = d.custom_height ? d.height : d.units * 7, step = d.custom_height || d.base.kind === 'flat' ? bite : 7
  return taller(core, d, o.size[2] + Math.min(500, Math.max(step, Math.round((now + by) / step) * step)) - now)
}

export interface Altered { p: Project; /** What stood in the way, if anything did. */ why: string }

/** Gives a bin an exact width (0) or depth (1), as it stands in the drawer. The right or back side
 *  moves first, or the other one with `low`, and then the opposite one if something is in the way.
 *  `cells` leaves out what reaches past the grid. Other bins change only with `link`. */
export function resize(core: Core, p: Project, id: string, k: 0 | 1, mm: number, { link = false, cells = false, low = false } = {}): Altered {
  const { drawer, items } = p, say = (v: number) => `${fmt(v, p.unit, p.unit === 'in' ? 3 : 1)} ${p.unit}`
  let next = items, all = blocks(core, p)
  const spot = all.find(b => b.id === id)
  if (!spot) return { p, why: '' }
  const seat = spot.grid && !!core.plan(drawer, []).plate && Math.abs(spot.pitch - drawer.pitch) < 0.01
  const past = (r: Rect) => cells ? core.fit(drawer, r, spot.half, spot.clearance)?.over ?? none : none
  const size = (r: Rect) => r[k + 2] - r[k] - past(r)[k] - past(r)[k + 2], slack = seat ? drawer.pitch / 2 : 0.01
  let now = outline(spot)
  for (const s of low ? [k, k + 2] : [k + 2, k]) {
    const to = [...now] as Rect; to[s] = s === k ? now[k + 2] - past(now)[k + 2] - mm : now[k] + past(now)[k] + mm
    const moved = core.stretch(drawer, all, { id, to, sides: [0, 1, 2, 3].map(n => n === s) as Four, link, step: 0.001 })
    next = reshape(core, drawer, next, moved); all = blocks(core, { ...p, items: next }); now = outline(all.find(b => b.id === id) ?? spot)
    if (size(now) >= mm - slack) break
  }
  // Whole cells or nothing: a part of one would only hang over the edge of the grid.
  if (cells && size(now) < mm - slack) return { p, why: 'There is no room for that many cells here.' }
  const no = next.filter((i, n) => i !== items[n]).map(i => made(core, i.design)).find(o => typeof o === 'string') as string | undefined
  if (no) return { p, why: no }
  return { p: next === items ? p : { ...p, items: next }, why: Math.abs(size(now) - mm) < 0.05 ? ''
    : size(now) < mm - slack ? `There is only room for ${say(now[k + 2] - now[k])} here.`
      : 'On the grid, bins end at a cell or at the wall, so this is the nearest. Choose “Any size” for exact sizes.' }
}

/** Whether an organizer goes through the drawer wall, and into how many others. */
function crowded(core: Core, p: Project, id: string): [number, number] {
  const all = blocks(core, p), me = all.find(b => b.id === id)
  if (!me) return [0, 0]
  const r = outline(me), { width, depth } = p.drawer, hair = 0.01
  return [+(r[0] < -hair || r[1] < -hair || r[2] > width + hair || r[3] > depth + hair),
    all.filter(b => { const o = outline(b); return b.id !== id && r[0] < o[2] - hair && o[0] < r[2] - hair && r[1] < o[3] - hair && o[1] < r[3] - hair }).length]
}
/** Whether a change puts it into a wall or a neighbor it was clear of. */
const worse = (core: Core, q: Project, p: Project, id: string) => { const was = crowded(core, p, id); return crowded(core, q, id).some((n, k) => n > was[k]) }

/** Changes the design of one organizer in the drawer, and nothing else in it.
 *  A bin keeps its old design when the new one can't be made or has no room.
 *  `low` says which sizes grow to the left or front of the bin itself. */
export function alter(core: Core, p: Project, id: string, next: Design, low: [boolean, boolean] = [false, false]): Altered {
  const item = p.items.find(i => i.id === id)
  if (!item) return { p, why: '' }
  const was = item.design, put = (design: Design): Project => ({ ...p, items: p.items.map(i => i.id === id ? { ...i, design } : i) })
  const old = made(core, was)
  if (next.kind !== 'bin' && was.kind !== 'bin' && typeof old !== 'string' && (next.width !== was.width || next.depth !== was.depth)) {
    // A holder asked to be another size keeps its far side, and stays out of its neighbors.
    const out = made(core, next)
    if (typeof out === 'string') return { p, why: out }
    let { x, y } = item
    for (const k of [0, 1] as const) { const side = (k + item.turn + (low[k] ? 0 : 2)) % 4, by = out.size[k] - old.size[k]; if (side === 0) x -= by; if (side === 1) y -= by }
    const q = settle(core, { ...p, items: p.items.map(i => i.id === id ? { ...i, x, y, design: next } : i) }, id)
    return worse(core, q, p, id) ? { p, why: 'There is no room for that size here.' } : { p: q, why: '' }
  }
  if (next.kind !== 'bin' || was.kind !== 'bin' || typeof old === 'string') return { p: settle(core, put(next), id), why: '' }
  if (next.base.kind === was.base.kind) {
    const grid = was.base.kind === 'grid', keys = grid ? ['nx', 'ny'] as const : ['width', 'depth'] as const
    if (keys.some(k => next[k] !== was[k])) {
      let q = p, why = ''
      for (const k of [0, 1] as const) if (next[keys[k]] !== was[keys[k]]) {
        const v = next[keys[k]], side = (k + item.turn + (low[k] ? 0 : 2)) % 4
        const r = resize(core, q, id, side % 2 as 0 | 1, grid ? v * was.base.pitch - was.base.clearance : v, { cells: grid, low: side < 2 })
        q = r.p; why ||= r.why
      }
      return { p: q, why }
    }
  }
  if (was.base.half && !next.base.half && next.base.kind === 'grid' && (next.nx % 1 || next.ny % 1)) return { p, why: 'This bin is not whole cells, so it needs its half-size feet.' }
  const out = made(core, next)
  if (typeof out === 'string') return { p, why: out }
  const foot = (o: Output, b: Base) => JSON.stringify([o.size[0], o.size[1], b.kind, b.half, b.pitch, b.clearance])
  if (foot(out, next.base) === foot(old, was.base)) return { p: put(next), why: '' }
  const q = settle(core, put(next), id)
  return worse(core, q, p, id) ? { p, why: 'There is no room for that where the bin stands. Move it or make it smaller first.' } : { p: q, why: '' }
}

export type RackDesign = { kind: RackKind } & Rack

/** A tool holder with one side near this size. Its rows are laid out again to suit:
 *  narrower takes more rows, and shallower takes fewer. */
export function stretched(core: Core, d: RackDesign, k: 0 | 1, mm: number, bite = 0): RackDesign {
  const b = d.base, grid = b.kind === 'grid', past = grid ? b.over[k] + b.over[k + 2] : 0, step = b.half ? 0.5 : 1
  const ask = tidy(Math.min(1000, grid ? Math.max(step, Math.round((mm - past + b.clearance) / b.pitch / step) * step) * b.pitch - b.clearance : Math.max(20, bite ? Math.round(mm / bite) * bite : mm)))
  const key = k ? 'depth' : 'width', now = made(core, d), size = (o: Output) => o.size[k] - past
  let next: RackDesign = { ...d, [key]: ask }
  if (k && !d.by_group && typeof now !== 'string' && ask < size(now) - 0.5) for (let lines = Math.min(12, count(d)); lines > 0; lines--) {
    const t = { ...d, width: 0, depth: 0, lines }, o = made(core, t)
    if (typeof o !== 'string' && size(o) <= ask + 0.5) { next = { ...t, depth: ask }; break }
  }
  const o = made(core, next)
  return typeof o === 'string' ? d : size(o) > ask + 0.5 ? { ...next, [key]: tidy(size(o)) } : next
}

/** As many of one size as go in a holder that stays the size it is. `next` is the holder with that size in row `i`.
 *  Every try is laid out for real, so gaps, labels and the other groups all count. */
export function fillUp(core: Core, was: RackDesign, next: RackDesign, i: number): { rack: RackDesign; n: number; full: boolean } | string {
  const b = was.base, grid = b.kind === 'grid', now = was.sizes.length ? made(core, was) : '', past = (k: number) => grid ? b.over[k] + b.over[k + 2] : 0
  const [width, depth] = ([['width', 0], ['depth', 1]] as const).map(([key, k]) => was[key] > 0 ? grid ? under(was[key], b) : was[key] : typeof now === 'string' ? 0 : tidy(now.size[k] - past(k)))
  if (!width || !depth) return 'Set the width and depth first, under Holder size. Then this fills it.'
  const name = next.sizes[i].size, cap = 200 - count({ ...next, sizes: next.sizes.filter((_, k) => k !== i) })
  if (cap < 1) return 'One organizer holds up to 200 tools, and the other groups take them all.'
  let n = 0
  try { n = core.most({ ...next, width, depth }, i) } catch (e) { return (e as Error).message }
  if (!n) return next.sizes.length > 1 ? `There is no room for ${name} beside the others at this size. Make the holder bigger or remove some.` : `This holder is too small for even one ${name}.`
  return { rack: { ...next, width, depth, sizes: next.sizes.map((s, k) => k === i ? { ...s, qty: n } : s) }, n, full: n === cap }
}

/** Pulls sides of a holder in the drawer. The sides and distances are the drawer's. */
export function pullRack(core: Core, p: Project, id: string, sides: Four, dx: number, dy: number, bite = 0): Altered {
  const item = p.items.find(i => i.id === id), b = item && block(core, item, p.unit)
  if (!item || !b || item.design.kind === 'bin') return { p, why: '' }
  const r = outline(b), low: [boolean, boolean] = [false, false]
  let next = item.design as RackDesign
  for (const s of [0, 1, 2, 3]) if (sides[s]) {
    const a = s % 2, own = (s - item.turn + 4) % 4, k = (own % 2) as 0 | 1
    low[k] = own < 2
    next = stretched(core, next, k, r[a + 2] - r[a] + (s < 2 ? -1 : 1) * (a ? dy : dx), bite)
  }
  return alter(core, p, id, next, low)
}

/** Makes a holder as wide as the open space around it, or as the printer allows, and only as deep as its tools need. */
export function spread(core: Core, p: Project, id: string, at: Rect): Altered {
  const item = p.items.find(i => i.id === id), me = item && block(core, item, p.unit)
  if (!item || !me || item.design.kind === 'bin') return { p, why: '' }
  const k = item.turn % 2, b = item.design.base, open = Math.min(at[k + 2] - at[k], Math.max(p.printer[0], p.printer[1]))
  const design = { ...item.design, base: { ...b, over: none }, width: b.kind === 'grid' ? under(open, b) : tidy(open), depth: 0 }, o = made(core, design)
  if (typeof o === 'string') return { p, why: o }
  const now = outline(me), put = (a: number, long: number) => Math.max(at[a], Math.min(now[a], at[a + 2] - long)), [w, d] = k ? [o.size[1], o.size[0]] : o.size
  const q = settle(core, { ...p, items: p.items.map(i => i.id === id ? { ...i, design, x: put(0, w), y: put(1, d) } : i) }, id)
  const same = JSON.stringify(q.items.find(i => i.id === id)) === JSON.stringify(item)
  return worse(core, q, p, id) ? { p, why: 'These tools need more room than there is here.' } : { p: same ? p : q, why: '' }
}

/** Stretches bins into gaps too narrow for a bin of their own. Wider openings stay, and so do sizes the printer can't make. */
export function closeGaps(core: Core, p: Project, bed: [number, number]): Project {
  const fits = (r: Rect) => { const [w, d] = [r[2] - r[0], r[3] - r[1]]; return (w <= bed[0] && d <= bed[1]) || (w <= bed[1] && d <= bed[0]) }
  const most = 40, bare = p.items.filter(i => i.design.kind === 'bin' && i.design.base.kind === 'flat')
  let q = p
  // On a baseplate the only small gaps are along the walls.
  if (core.plan(p.drawer, []).plate) for (const { id } of p.items) for (const s of [0, 1, 2, 3]) {
    const i = q.items.find(i => i.id === id)!, next = toWall(core, q, i, [0, 1, 2, 3].map(n => n === s) as Four, blocks(core, q)), b = next !== i && block(core, next, p.unit)
    if (b && fits(outline(b))) q = { ...q, items: q.items.map(o => o.id === id ? next : o) }
  }
  for (const { id } of bare) for (const s of [0, 1, 2, 3]) {
    const all = blocks(core, q), b = all.find(b => b.id === id)
    if (!b) break
    const to = outline(b); to[s] += s < 2 ? -most : most
    const moved = core.stretch(q.drawer, all, { id, to, sides: [0, 1, 2, 3].map(n => n === s) as [boolean, boolean, boolean, boolean], link: false, step: 0.001 })
    const r = moved[0]?.at, by = r ? Math.abs(r[s] - outline(b)[s]) : 0
    if (!r || by < 0.05 || by > most - 0.1) continue
    const next = reshape(core, q.drawer, q.items, moved)
    if (fits(r) && typeof made(core, next.find(i => i.id === id)!.design) !== 'string') q = { ...q, items: next }
  }
  return q
}

/** Swaps between a grid baseplate and bins of any size. */
export function regrid(core: Core, p: Project, grid: boolean): Project {
  const next = { ...p, drawer: { ...p.drawer, grid } }
  if (!grid) return { ...next, items: p.items.map(i => {
    // A rack may lose the spare part of its cells. It shrinks about its middle, so its tools stay where they were.
    const item = { ...i, design: flat(i.design) }, was = block(core, i, p.unit), now = block(core, item, p.unit)
    if (!was || !now) return item
    const a = outline(was), b = outline(now)
    return { ...item, x: i.x + (a[2] - a[0] - b[2] + b[0]) / 2, y: i.y + (a[3] - a[1] - b[3] + b[1]) / 2 }
  }) }
  if (!core.plan(next.drawer, []).plate) return next
  // Each one goes to the nearest open seat, then to any open seat.
  const there: Block[] = []
  return { ...next, items: p.items.map(i => {
    // Whole cells inside its old size, or a bit more if its compartments need it.
    const fit = [feet(i.design, next.drawer), feet(i.design, next.drawer, true)].find(d => typeof made(core, d) !== 'string')
    const item = { ...i, design: fit ?? i.design }, b = block(core, item, p.unit)
    if (!b) return item
    const near = core.snap(next.drawer, there, b), s = near.free ? near : core.spot(next.drawer, there, b) ?? near
    there.push({ ...b, x: s.x, y: s.y, turn: s.turn })
    return { ...item, x: s.x, y: s.y, turn: s.turn }
  }).map((i, k) => {
    // One that stood against a wall goes back to it.
    const b = block(core, p.items[k], p.unit), r = b && outline(b), { width, depth, gap } = next.drawer
    if (!r || i.turn !== p.items[k].turn) return i
    const done = toWall(core, next, i, [r[0] - gap < 1, r[1] - gap < 1, width - gap - r[2] < 1, depth - gap - r[3] < 1], there)
    const now = done !== i && block(core, done, p.unit); if (now) there[there.findIndex(b => b.id === i.id)] = now
    return done
  }) }
}

/** On smaller cells a bin can get too small for its compartments. It takes the fewest more cells that hold them. */
function roomy(core: Core, d: Design): Design {
  if (d.kind !== 'bin' || typeof made(core, d) !== 'string') return d
  const s = d.base.half ? 0.5 : 1, more = [[1, 0], [0, 1], [1, 1], [2, 0], [0, 2], [2, 1], [1, 2], [2, 2]].map(([x, y]) => ({ ...d, nx: d.nx + x * s, ny: d.ny + y * s }))
  return more.find(d => typeof made(core, d) !== 'string') ?? d
}

/** Changes the drawer and carries the organizers along with its grid. */
export function redraw(core: Core, p: Project, drawer: Drawer): Project {
  const was = core.plan(p.drawer, []), now = core.plan(drawer, [])
  // The same kind of layout: things stay in their cells and on their walls.
  if (!!was.plate === !!now.plate && drawer.pitch === p.drawer.pitch) {
    const moved = core.carry(p.drawer, drawer, blocks(core, p), [p.printer[0], p.printer[1]])
    const next = reshape(core, drawer, p.items, moved)
    return { ...p, drawer, items: next.map((i, k) => typeof made(core, i.design) === 'string' ? p.items[k] : i) }
  }
  const dx = now.origin[0] - was.origin[0], dy = now.origin[1] - was.origin[1], both = was.plate && now.plate
  const items = p.items.map(trimmed).map(i => {
    const b = i.design.base
    if (b.kind !== 'grid' || !both) return i
    // A new grid size keeps each organizer in the same cell.
    const k = drawer.pitch / p.drawer.pitch, to = (v: number, a: number, d: number) => k === 1 ? v + d : a + d + (v - a) * k
    return { ...i, x: to(i.x, was.origin[0], dx), y: to(i.y, was.origin[1], dy), design: b.pitch === p.drawer.pitch ? roomy(core, feet(i.design, drawer)) : i.design }
  })
  return settle(core, { ...p, drawer, items })
}

/** Gives grid feet to the organizers that need them. */
export const footed = (core: Core, p: Project, ids: Set<string>) => settle(core, { ...p, items: p.items.map(i => ids.has(i.id) ? { ...i, design: feet(i.design, p.drawer) } : i) })

let minted = 0
export const newId = () => `${Date.now().toString(36)}${(minted++).toString(36)}${Math.random().toString(36).slice(2, 5)}`

/** Every drawer in the project, up to date. */
export const shelves = (p: Project): Shelf[] => p.drawers.map(s => s.id === p.at ? { ...s, drawer: p.drawer, items: p.items } : s)

export function openShelf(p: Project, id: string): Project {
  const drawers = shelves(p), s = drawers.find(s => s.id === id)
  return s ? { ...p, drawers, at: id, drawer: s.drawer, items: s.items, editing: null } : p
}

/** Starts another drawer of the same size, empty or with a copy of everything, and opens it. */
export function newShelf(p: Project, copy = false): Project {
  const drawers = shelves(p), k = drawers.findIndex(s => s.id === p.at), id = newId()
  let n = 1; while (drawers.some(s => s.name === `Drawer ${n}`)) n++
  const s: Shelf = { id, name: `Drawer ${n}`, drawer: p.drawer, items: copy ? p.items.map(i => ({ ...i, id: newId() })) : [] }
  return openShelf({ ...p, drawers: copy ? drawers.toSpliced(k + 1, 0, s) : [...drawers, s] }, id)
}

/** Removes the open drawer and opens the one beside it. The last one stays. */
export function dropShelf(p: Project): Project {
  const drawers = shelves(p), k = drawers.findIndex(s => s.id === p.at), left = drawers.filter(s => s.id !== p.at)
  if (!left.length) return p
  const s = left[Math.min(k, left.length - 1)]
  return { ...p, drawers: left, at: s.id, drawer: s.drawer, items: s.items, editing: null }
}

/** Puts a copy of a design in the first open place, or says there is none. */
export function add(core: Core, p: Project, d: Design, name?: string, turn = 0): { p: Project; id: string } | null {
  // Nothing in a drawer hangs on a wall.
  const own = { ...d, hang: 'none' } as Design, fit = p.drawer.grid && core.plan(p.drawer, []).plate ? feet(own, p.drawer) : flat(own)
  const item: Placed = { id: newId(), design: fit, x: 0, y: 0, turn, ...(name ? { name } : {}) }
  const b = block(core, item, p.unit), s = b && core.spot(p.drawer, blocks(core, p), b)
  return s ? { p: { ...p, items: [...p.items, { ...item, x: s.x, y: s.y, turn: s.turn }] }, id: item.id } : null
}

/** Quarter turn about the middle, then to the nearest place that fits. */
export function spin(core: Core, p: Project, id: string): Project {
  const there = blocks(core, p).filter(b => b.id !== id)
  const items = p.items.map(was => {
    const i = was.id === id ? trimmed(was) : was, b = i.id === id && block(core, i, p.unit)
    if (!b) return i
    const [w, d] = i.turn % 2 ? [b.d, b.w] : [b.w, b.d], turn = (i.turn + 1) % 4
    const s = core.snap(p.drawer, [], { ...b, turn, x: i.x + (w - d) / 2, y: i.y + (d - w) / 2 })
    return toWall(core, p, { ...i, turn, x: s.x, y: s.y }, overHere(was).map(v => v > 0) as Four, there)
  })
  return { ...p, items }
}

/** Row-major placement of a centred part whose front left corner is at x, y. */
export function matrix(x: number, y: number, z: number, turn: number, w: number, d: number): number[] {
  const [c, s] = [[1, 0], [0, 1], [-1, 0], [0, -1]][turn % 4], [a, b] = turn % 2 ? [d, w] : [w, d]
  return [c, -s, 0, x + a / 2, s, c, 0, y + b / 2, 0, 0, 1, z]
}

export interface History { past: Project[]; now: Project; next: Project[]; tag: string; at: number }
export type Act = { do: 'set'; next: Project; tag: string } | { do: 'undo' } | { do: 'redo' }

/** Quick edits of the same field count as one step. */
export function history(h: History, a: Act): History {
  if (a.do === 'undo') return h.past.length ? { past: h.past.slice(0, -1), now: h.past.at(-1)!, next: [h.now, ...h.next], tag: '', at: 0 } : h
  if (a.do === 'redo') return h.next.length ? { past: [...h.past, h.now], now: h.next[0], next: h.next.slice(1), tag: '', at: 0 } : h
  const same = a.tag !== '' && a.tag === h.tag && Date.now() - h.at < 800
  return { past: same ? h.past : [...h.past, h.now].slice(-200), now: a.next, next: [], tag: a.tag, at: Date.now() }
}

const INCH = 25.4
/** Whether an inch size ends on the fourth place, as 3/16 = 0.1875 does. */
const fourth = (mm: number) => Math.abs(mm / INCH * 1e4 - Math.round(mm / INCH * 1e4)) < 1e-4
export const fmt = (mm: number, unit: Unit, places = unit === 'in' ? fourth(mm) ? 4 : 3 : 2) => String(+(unit === 'in' ? mm / INCH : mm).toFixed(places))

export interface Column { key: string; name: string; short: string; main: boolean; help: string }
export const columns: Record<RackKind, Column[]> = {
  socket: [
    { key: 'od', name: 'Diameter', short: 'Diameter', main: true, help: 'Outside diameter at the hex end' },
    { key: 'drive_od', name: 'Drive end diameter', short: 'Drive end', main: true, help: 'Outside diameter at the ratchet end. Small sockets are often wider here' },
    { key: 'length', name: 'Length', short: 'Length', main: true, help: 'Overall length' },
  ],
  wrench: [
    { key: 'length', name: 'Length', short: 'Length', main: true, help: 'Overall length' },
    { key: 'head_w', name: 'Open end width', short: 'Head', main: true, help: 'Widest point across the open end' },
    { key: 'head_t', name: 'Open end thickness', short: 'Thick', main: true, help: 'Thickness of the open end' },
    { key: 'box_od', name: 'Box end diameter', short: 'Box', main: false, help: 'Outside diameter of the box end' },
    { key: 'box_t', name: 'Box end thickness', short: 'Box thick', main: false, help: 'Thickness of the box end' },
    { key: 'shank_w', name: 'Shank width', short: 'Shank', main: false, help: 'Width of the straight part' },
  ],
  collet: [
    { key: 'od', name: 'Diameter', short: 'Diameter', main: true, help: 'Widest point of the collet' },
    { key: 'length', name: 'Length', short: 'Length', main: true, help: 'Overall length' },
  ],
  cutter: [
    { key: 'shank', name: 'Shank diameter', short: 'Shank', main: true, help: 'Diameter of the smooth end' },
    { key: 'length', name: 'Length', short: 'Length', main: true, help: 'Overall length' },
    { key: 'flute', name: 'Length of cut', short: 'Cut', main: false, help: 'Length of the cutting part. It only changes the picture' },
  ],
  hand: [
    { key: 'length', name: 'Length', short: 'Length', main: true, help: 'Overall length' },
    { key: 'handle_d', name: 'Handle diameter', short: 'Handle', main: true, help: 'Widest point of the handle, or of an extension’s socket end' },
    { key: 'shaft_d', name: 'Shaft diameter', short: 'Shaft', main: true, help: 'Widest point of the shaft' },
    { key: 'handle_l', name: 'Handle length', short: 'Handle long', main: false, help: 'How long the thick end is' },
    { key: 'head_d', name: 'Other end width', short: 'Head', main: false, help: 'Widest point of the other end, such as a ratchet’s head. The same as the shaft for a plain one' },
    { key: 'head_l', name: 'Other end length', short: 'Head long', main: false, help: 'How long that end is' },
    { key: 'head_t', name: 'Other end thickness', short: 'Head thick', main: false, help: 'How thick that end is, lying flat' },
  ],
  slant: [{ key: 'width', name: 'Slot width', short: 'Slot', main: true, help: 'Room between two dividers, measured square to them' }],
  rail: [
    { key: 'across', name: 'Width at the rail', short: 'Shaft', main: true, help: 'Widest point of the part that goes through: a shaft, a handle under a hammer’s head, or a pair of plier jaws' },
    { key: 'top_w', name: 'Top width', short: 'Top', main: true, help: 'Widest point of what stays above the rail, such as a handle or a hammer’s head' },
    { key: 'deep', name: 'Front to back at the rail', short: 'Deep', main: false, help: 'Thickness of the part that goes through, front to back' },
    { key: 'top_d', name: 'Top, front to back', short: 'Top deep', main: false, help: 'Thickness of what stays above the rail, front to back' },
    { key: 'long', name: 'Hangs down', short: 'Long', main: false, help: 'Length below the rail' },
  ],
  steps: [
    { key: 'across', name: 'Width', short: 'Width', main: true, help: 'Widest point of the part in the hole. For a hex, across its flats' },
    { key: 'hole', name: 'Hole depth', short: 'Hole', main: true, help: 'How deep it goes in' },
    { key: 'deep', name: 'Front to back', short: 'Deep', main: false, help: 'The other way across the part in the hole' },
    { key: 'top_w', name: 'Width above the hole', short: 'Top', main: false, help: 'Widest point of the handle, so neighbors don’t touch' },
    { key: 'long', name: 'Length', short: 'Length', main: false, help: 'Overall length. Short things go in front' },
  ],
}

/** What to measure on a tool. A cutter in its case is held by the case. */
export const measured = (kind: RackKind, r: Rack) => kind === 'wrench' && r.ends !== 'combo' ? twoEnds : kind === 'cutter' && r.hold === 'case' ? [...cases, ...columns.cutter.map(c => ({ ...c, main: false }))] : columns[kind]
const twoEnds: Column[] = [
  { ...columns.wrench[0] },
  { key: 'head_w', name: 'Front end width', short: 'Head', main: true, help: 'Widest point across the front end' },
  { key: 'head_t', name: 'Front end thickness', short: 'Thick', main: true, help: 'Thickness of the front end' },
  { key: 'box_od', name: 'Back end width', short: 'Back', main: false, help: 'Widest point across the back end' },
  { key: 'box_t', name: 'Back end thickness', short: 'Back thick', main: false, help: 'Thickness of the back end' },
  columns.wrench[5],
]
const cases: Column[] = [
  { key: 'case_w', name: 'Case width', short: 'Width', main: true, help: 'Widest point across the plastic case' },
  { key: 'case_h', name: 'Case height', short: 'Height', main: true, help: 'Height of the case lying down' },
  { key: 'case_l', name: 'Case length', short: 'Length', main: true, help: 'Length of the closed case' },
]

/** Rows in size order. Repeats are left out, except for cutters: shops keep several of a size. */
export function ordered(rows: Row[], nominal: (size: string) => number, repeats = false): Row[] {
  const seen = new Set<string>()
  return rows.filter(r => repeats || !seen.has(r.size) && seen.add(r.size)).sort((a, b) => nominal(a.size) - nominal(b.size))
}

export function fromSet(s: ToolSet, rack: Rack): Rack {
  return {
    ...rack, series: s.series ?? '', ...(s.cutter ? { cutter: s.cutter, title: s.cutter === rack.cutter ? rack.title : '', by_group: false } : {}), ...(s.kind === 'wrench' ? { ends: 'combo' as const } : {}), system: s.system, points: s.points || rack.points, drive: s.drive || rack.drive,
    sizes: s.rows.map(r => ({ size: r.size, pins: Object.fromEntries(Object.entries(r.dims).map(([k, v]) => [k, { v, published: true }])) })),
  }
}

/** The project with another printer. Holders that print in pieces are cut to suit it. */
export function printing(p: Project, printer: Project['printer']): Project {
  const cut = (r: Rack): Rack => r.split ? { ...r, bed: [printer[0], printer[1]] } : r
  return { ...p, printer, socket: cut(p.socket), wrench: cut(p.wrench), collet: cut(p.collet), cutter: cut(p.cutter), hand: cut(p.hand), slant: cut(p.slant), rail: cut(p.rail), steps: cut(p.steps) }
}

/** Hand tools or wrenches, ready to hang from a rail. Sizes that were only estimates stay estimates. */
export function railed(rail: Rack, from: RackDesign, rows: ResolvedRow[], forms: { rails: Stood[]; hand: Record<string, string> }): Rack {
  const sizes = from.sizes.map((s, i): Row => {
    const d = rows[i]?.dims ?? {}, v = (k: string) => d[k]?.v ?? 0, flat = from.kind === 'wrench', ratchet = !flat && forms.hand[s.form ?? ''] === 'Ratchets'
    const want: Record<string, [number, string]> = flat
      ? { across: [v('shank_w'), 'shank_w'], deep: [Math.min(v('head_t'), v('box_t')), 'box_t'], top_w: [v('box_od'), 'box_od'], top_d: [v('box_t'), 'box_t'], long: [v('length') - v('box_od'), 'length'] }
      : ratchet ? { across: [v('shaft_d'), 'shaft_d'], deep: [v('shaft_d'), 'shaft_d'], top_w: [v('head_d'), 'head_d'], top_d: [v('head_t'), 'head_t'], long: [v('length') - v('head_l'), 'length'] }
        : { across: [Math.max(v('shaft_d'), v('head_d')), 'shaft_d'], top_w: [v('handle_d'), 'handle_d'], long: [v('length') - v('handle_l'), 'length'] }
    const shape = flat || ratchet ? 'wrench' : 'round', near = forms.rails.filter(f => f.shape === shape && (f.id === 'ratchet') === ratchet).sort((a, b) => Math.abs(a.dims[0] - want.across[0]) - Math.abs(b.dims[0] - want.across[0]))[0]
    return { size: s.size, label: s.label, qty: s.qty, form: near.id, pins: Object.fromEntries(Object.entries(want).filter(([, [n, k]]) => n > 0 && d[k]?.s !== 'estimated').map(([k, [n]]) => [k, { v: tidy(n) }])) }
  })
  return { ...rail, sizes }
}

/** Whether a holder can print in pieces. */
export const splits = (kind: RackKind, r: Rack) => kind === 'wrench' || kind === 'hand' ? r.hold !== 'blocks' : kind === 'cutter' ? r.hold === 'stand' : true

/** Rows for more sizes, with the maker's numbers when the list is still that maker's set. */
export function published(kind: RackKind, rack: Rack, sets: ToolSet[], sizes: string[]): Row[] {
  const same = (s: ToolSet) => rack.sizes.filter(r => { const o = s.rows.find(o => o.size === r.size); return o && Object.entries(o.dims).every(([k, v]) => r.pins[k]?.published && r.pins[k].v === v) }).length
  const best = sets.filter(s => s.kind === kind && s.system === rack.system && (s.series ?? '') === rack.series && (kind !== 'socket' || s.drive === rack.drive)).map(s => ({ s, n: same(s) })).sort((a, b) => b.n - a.n)[0]
  return sizes.map(size => {
    const o = best?.n ? best.s.rows.find(r => r.size === size) : undefined
    return { size, pins: o ? Object.fromEntries(Object.entries(o.dims).map(([k, v]) => [k, { v, published: true }])) : {} }
  })
}

/** Sets a measurement on the first or last size and scales the sizes between.
 *  The maker's numbers between give way. Anything the user measured stays. */
export function scale(kind: RackKind, rack: Rack, key: string, end: 0 | 1, v: number | null): Rack {
  const last = rack.sizes.length - 1, at = end ? last : 0
  return { ...rack, sizes: rack.sizes.map((r, i) => {
    const pins = { ...r.pins }
    // The drive end of a straight socket is as wide as the rest, so it follows.
    if (kind === 'socket' && key === 'od' && pins.drive_od?.published && pins.od && pins.drive_od.v <= pins.od.v + 0.001) delete pins.drive_od
    if (i === at) { if (v === null) delete pins[key]; else pins[key] = { v } } else if (i > 0 && i < last && pins[key]?.published) delete pins[key]
    return { ...r, pins }
  }) }
}

/** Starts or ends the list at another size. New sizes come from `more`. */
export function reach(rack: Rack, rows: ResolvedRow[], end: 0 | 1, size: string, nominal: (s: string) => number, expand: (t: string) => string[], more: (s: string[]) => Row[]): Rack {
  const to = nominal(size), old = rack.sizes[end ? rack.sizes.length - 1 : 0], from = nominal(old.size), out = end ? to > from : to < from, hair = 0.001
  if (Math.abs(to - from) < hair) return rack
  if (out) {
    const list = expand(end ? `${old.size} to ${size}` : `${size} to ${old.size}`).filter(s => Math.abs(nominal(s) - from) > hair)
    return { ...rack, sizes: ordered([...rack.sizes, ...more(list)], nominal) }
  }
  const far = nominal(rack.sizes[end ? 0 : rack.sizes.length - 1].size)
  if (end ? to < far - hair : to > far + hair) throw new Error('The first size must be smaller than the last.')
  // The new end keeps the size it had, so the sizes between don't move.
  const keep = rack.sizes.map((r, i) => ({ r, i })).filter(({ r }) => { const n = nominal(r.size); return end ? n <= to + hair : n >= to - hair })
  const edge = end ? keep.at(-1)! : keep[0], cut = rack.sizes.filter(r => !keep.some(k => k.r === r))
  const held = Object.fromEntries(Object.entries(rows[edge.i]?.dims ?? {}).filter(([k, c]) => c.s === 'between' && cut.some(r => r.pins[k])).map(([k, c]) => [k, { v: +c.v.toFixed(4) }]))
  return { ...rack, sizes: keep.map(k => k === edge ? { ...k.r, pins: { ...held, ...k.r.pins } } : k.r) }
}

/** The joined compartments that make sense: inside the bin, and clear of each other. */
export function joined(b: Bin): P4[] {
  const out: P4[] = []
  for (const [a, c, d, e] of b.merge) {
    const m: P4 = [a, c, Math.min(d, b.cols.length - 1), Math.min(e, b.rows.length - 1)]
    if (m[0] <= m[2] && m[1] <= m[3] && (m[0] !== m[2] || m[1] !== m[3]) && out.every(o => m[2] < o[0] || o[2] < m[0] || m[3] < o[1] || o[3] < m[1])) out.push(m)
  }
  return out
}

/** How many tools a rack holds. */
export const count = (r: Rack) => r.sizes.reduce((n, s) => n + Math.max(1, s.qty ?? 1), 0)

/** Adds groups to a list of cutters. A group that is already there grows instead. */
export function join(rack: Rack, groups: Row[], nominal: (size: string) => number): Rack {
  const near = (a: Row, b: Row) => a.size === b.size && !a.label && ['length', 'shank', 'case_w', 'case_h', 'case_l'].every(k => Math.abs((a.pins[k]?.v ?? 0) - (b.pins[k]?.v ?? 0)) < 0.01)
  const sizes = [...rack.sizes]
  for (const g of groups) {
    const k = sizes.findIndex(s => near(s, g))
    if (k < 0) sizes.push(g); else sizes[k] = { ...sizes[k], qty: Math.max(1, sizes[k].qty ?? 1) + (g.qty ?? 1) }
  }
  // The first real quantity turns a plain list into rows of groups.
  const first = rack.sizes.every(s => (s.qty ?? 1) < 2) && groups.some(g => (g.qty ?? 1) > 1) && sizes.length <= 6
  return { ...rack, by_group: rack.by_group || first, sizes: ordered(sizes, nominal, true) }
}

/** Sets one measurement on some rows, or hands it back to the app with null. */
export function pin(rack: Rack, rows: number[], key: string, v: number | null): Rack {
  const sizes = rack.sizes.map((r, i) => {
    if (!rows.includes(i)) return r
    const pins = { ...r.pins }
    // A straight-sided socket has one diameter, so both ends move together.
    const both = key === 'od' && pins.drive_od?.published && pins.od && pins.drive_od.v === pins.od.v
    if (v === null) delete pins[key]; else pins[key] = { v }
    if (both) { if (v === null) delete pins.drive_od; else pins.drive_od = { v } }
    return { ...r, pins }
  })
  return { ...rack, sizes }
}

export type Built = { out: Output; error: null } | { out: null; error: string }
export type { ResolvedRow }
