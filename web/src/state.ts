import type { Bin, Block, Cutter, Design, Drawer, Four, Moved, Output, Rack, Rect, ResolvedRow, Row, ToolSet } from './engine/types.ts'
import type { Core } from './engine/core.ts'

export type DesignKind = Design['kind']
export type Kind = DesignKind | 'drawer'
export type RackKind = 'socket' | 'wrench' | 'collet' | 'cutter'
export type Unit = 'mm' | 'in'
/** An organizer in the drawer. It keeps its own copy of its design. */
export interface Placed { id: string; name?: string; design: Design; x: number; y: number; turn: number }
export interface Shelf { id: string; name: string; drawer: Drawer; items: Placed[] }
export interface Project {
  kind: Kind; bin: Bin; socket: Rack; wrench: Rack; collet: Rack; cutter: Rack; unit: Unit; printer: [number, number, number]
  /** The open drawer. `drawers` lists them all, but its copy of the open one is out of date: use `shelves`. */
  drawer: Drawer; items: Placed[]; drawers: Shelf[]; at: string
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

/** Drills named by a number or a letter need no unit. */
export const gauge = (size: string) => /^(#|[a-z]$)/i.test(size.trim())

export const cutters: Record<Cutter, string> = { mill: 'End mills', ball: 'Ball end mills', chamfer: 'Chamfer mills', drill: 'Drills' }

/** Names an organizer by what is in it. */
export function called(d: Design, unit: Unit): string {
  if (d.kind === 'bin') {
    const l = d.labels.filter(Boolean)
    if (d.tab !== 'none' && l.length) return l.length > 3 ? `${l.slice(0, 2).join(', ')} and ${l.length - 2} more` : l.join(', ')
    return d.base.kind === 'grid' ? `Bin ${d.nx} × ${d.ny}` : `Tray ${fmt(d.width, unit, unit === 'in' ? 2 : 0)} × ${fmt(d.depth, unit, unit === 'in' ? 2 : 0)}`
  }
  if (d.kind === 'cutter' && d.title.trim()) return d.title.trim()
  const s = d.sizes, tail = seriesNamed(d) || s.length && gauge(s.at(-1)!.size) ? '' : d.system === 'mm' ? ' mm' : ' in'
  return `${d.kind === 'collet' && d.series ? d.series + ' collets' : { socket: 'Sockets', wrench: 'Wrenches', collet: 'Collets', cutter: cutters[d.cutter] }[d.kind]} ${s[0]?.size ?? ''}${s.length > 1 ? ` to ${s.at(-1)!.size}` : ''}${tail}`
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
function feet<D extends Design>(d: D, drawer: Drawer, up = false): D {
  const base = { ...d.base, kind: 'grid' as const, pitch: drawer.pitch, over: none }, whole = (mm: number) => { const n = (mm + base.clearance) / base.pitch, half = Math.round(n * 2) / 2; return half >= 0.5 && Math.abs(n - half) < 0.001 ? half : Math.max(1, up ? Math.ceil(n) : Math.floor(n + 0.01)) }
  return d.kind === 'bin' && d.base.kind === 'flat' ? { ...d, nx: whole(d.width), ny: whole(d.depth), base } : { ...d, base }
}
/** Takes the grid feet off and keeps the size. */
function flat<D extends Design>(d: D): D {
  if (d.base.kind === 'flat') return d
  const o = d.base.over, base = { ...d.base, kind: 'flat' as const, over: none }, mm = (n: number, more: number) => tidy(n * base.pitch - base.clearance + more)
  return d.kind === 'bin' ? { ...d, width: mm(d.nx, o[0] + o[2]), depth: mm(d.ny, o[1] + o[3]), lip: 'none', lid: d.lid === 'stack' ? 'flat' : d.lid, base } : { ...d, base }
}

export const outline = (b: Block): Rect => { const [w, d] = b.turn % 2 ? [b.d, b.w] : [b.w, b.d]; return [b.x, b.y, b.x + w, b.y + d] }

/** Gives an organizer a new outline in the drawer. Only bins change their own size.
 *  On a baseplate that is whole cells, plus whatever reaches past them to a wall. */
export function sized(core: Core, drawer: Drawer, i: Placed, at: Rect): Placed {
  const d = i.design, base = d.base, moved = { ...i, x: at[0], y: at[1] }
  const f = base.kind === 'grid' && Math.abs(base.pitch - drawer.pitch) < 0.01 ? core.fit(drawer, at, base.half, base.clearance) : null
  if (f) {
    const own = { ...base, over: [0, 1, 2, 3].map(k => tidy(f.over[(k + i.turn) % 4])) as Rect }, [nx, ny] = i.turn % 2 ? [f.cells[1], f.cells[0]] : f.cells
    return { ...moved, design: d.kind === 'bin' ? { ...d, nx, ny, base: own } : { ...d, base: own } }
  }
  if (d.kind !== 'bin') return moved
  const [a, b] = [at[2] - at[0], at[3] - at[1]], [w, h] = i.turn % 2 ? [b, a] : [a, b], nx = cells(w, base), ny = cells(h, base)
  const whole = (n: number, mm: number) => Math.abs(n * base.pitch - base.clearance - mm) < 0.02
  return { ...moved, design: base.kind === 'grid' && whole(nx, w) && whole(ny, h) ? { ...d, nx, ny, base: { ...base, over: none } } : { ...flat(d), width: tidy(w), depth: tidy(h) } }
}
export const reshape = (core: Core, drawer: Drawer, items: Placed[], moved: Moved[]) => items.map(i => { const m = moved.find(m => m.id === i.id); return m ? sized(core, drawer, i, m.at) : i })

/** A bin with another outside height. It stays in 7 mm steps when it was and still can. */
export function taller(core: Core, d: { kind: 'bin' } & Bin, mm: number): { kind: 'bin' } & Bin {
  const o = made(core, d); if (typeof o === 'string') return d
  const now = d.custom_height ? d.height : d.units * 7, h = tidy(now + mm - o.size[2]), units = Math.round(h / 7)
  return !d.custom_height && Math.abs(units * 7 - h) < 0.01 ? { ...d, units } : { ...d, custom_height: true, height: h }
}

/** The same, pulled up or down by hand. */
export function lifted(core: Core, d: { kind: 'bin' } & Bin, by: number, bite: number) {
  const o = made(core, d); if (typeof o === 'string') return d
  const now = d.custom_height ? d.height : d.units * 7, step = d.custom_height || d.base.kind === 'flat' ? bite : 7
  return taller(core, d, o.size[2] + Math.min(500, Math.max(step, Math.round((now + by) / step) * step)) - now)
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
  if (!grid) return { ...next, items: p.items.map(i => ({ ...i, design: flat(i.design) })) }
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
    return { ...i, x: to(i.x, was.origin[0], dx), y: to(i.y, was.origin[1], dy), design: b.pitch === p.drawer.pitch ? feet(i.design, drawer) : i.design }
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
  const fit = p.drawer.grid && core.plan(p.drawer, []).plate ? feet(d, p.drawer) : flat(d)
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
}

/** What to measure on a tool. A cutter in its case is held by the case. */
export const measured = (kind: RackKind, r: Rack) => kind === 'cutter' && r.hold === 'case' ? [...cases, ...columns.cutter.map(c => ({ ...c, main: false }))] : columns[kind]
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
    ...rack, series: s.series ?? '', ...(s.cutter ? { cutter: s.cutter, title: s.cutter === rack.cutter ? rack.title : '', by_group: false } : {}), system: s.system, points: s.points || rack.points, drive: s.drive || rack.drive,
    sizes: s.rows.map(r => ({ size: r.size, pins: Object.fromEntries(Object.entries(r.dims).map(([k, v]) => [k, { v, published: true }])) })),
  }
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
