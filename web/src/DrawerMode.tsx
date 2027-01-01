import { useEffect, useMemo, useRef, useState } from 'react'
import { ColorFields, Schemes, SpoolList, Swatches } from './Colors.tsx'
import { dressed, hue, keyOf, painter, plain, shade, spools, tint, wears } from './colors.ts'
import { packDrawer, slug, spoolsOf, tooBig, type DrawerKind, type Used } from './engine/pack.ts'
import type { Bin, Design, Drawer, P2, Part, Rect, Reference, Shown } from './engine/types.ts'
import { mesher } from './engine/workers.ts'
import { Check, Count, Entry, Folds, Icon, Length, Pick, Section } from './fields.tsx'
import { BinHeight, BinInside, BinOutside, MagnetSize } from './panels.tsx'
import { download, Line, Name, Sheet, type Job, type Mode } from './shared.tsx'
import { add, printing, alter, block, blocks, called, closeGaps, design, dropShelf, footed, lifted, made, matrix, newId, newShelf, openShelf, outline, pullRack, redraw, regrid, reshape, resize, shelves, sized, spin, spread, taller, type Altered, type DesignKind, type Placed, type Project } from './state.ts'
import type { Ghost, Sides, Stood } from './viewport.ts'

/** Meshes by design, kept while the app is open. */
const meshes = new Map<string, { shown: Shown[]; clash: number }>()
/** Which of a selected bin's settings are open. They stay that way from bin to bin. */
const folds = new Map([['Size', true], ['Colors', true], ['Compartments', true]])
/** Smallest side a drawn bin may have. */
const LEAST = 19.9
const kindName: Record<DesignKind, string> = { bin: 'Bin', socket: 'Sockets', wrench: 'Wrenches', collet: 'Collets', cutter: 'Cutters', hand: 'Hand tools', slant: 'Slanted rack', rail: 'Tool rail', steps: 'Stepped stand' }

export function DrawerMode({ core, p, set, view, read, show, menu, setMenu, message, setMessage, setDims, onDim, land }: Mode) {
  const { drawer, items } = p, L = { unit: p.unit, read }, bed: [number, number] = [p.printer[0], p.printer[1]]
  const [sel, setSel] = useState<string | null>(land.current), [want, setWant] = useState<[number, number]>([2, 2])
  const [about, setAbout] = useState<P2>([100, 100]), [pen, setPen] = useState(false), [link, setLink] = useState(true)
  const [job, setJob] = useState<Job>(null), [, bump] = useState(0)

  const drawers = shelves(p), here = drawers.find(s => s.id === p.at)!, [every, setEvery] = useState(false), [plateHue, setPlateHue] = useState(false)
  useEffect(() => { land.current = null }, [land])

  const spots = useMemo(() => blocks(core, p), [core, items, p.unit]) // eslint-disable-line
  const planned = useMemo(() => {
    try { return { plan: core.plan(drawer, spots), plates: core.plates(drawer, bed), error: '' } }
    catch (e) { return { plan: null, plates: null, error: (e as Error).message } }
  }, [core, drawer, spots, bed[0], bed[1]]) // eslint-disable-line
  const { plan, plates } = planned

  // Every different design, once.
  const plateKeys = useMemo(() => plates?.pieces.map(x => 'plate' + JSON.stringify(x.parts)) ?? [], [plates])
  const jobs = useMemo(() => {
    const all = new Map<string, { parts: Part[]; refs: Reference[] }>()
    plates?.pieces.forEach((x, i) => all.set(plateKeys[i], { parts: x.parts, refs: [] }))
    for (const i of items) { const o = made(core, i.design); if (typeof o !== 'string') all.set(keyOf(i.design), o) }
    return all
  }, [core, items, plates, plateKeys])
  useEffect(() => {
    let live = true
    void (async () => {
      if (meshes.size > 300) for (const k of meshes.keys()) if (!jobs.has(k)) meshes.delete(k)
      for (const [key, o] of jobs) {
        if (meshes.has(key)) continue
        try {
          const r = await mesher.call<{ shown: Shown[]; clash: unknown[] }>('build', { parts: o.parts, refs: o.refs }, 30_000)
          meshes.set(key, { shown: key.startsWith('plate') ? r.shown.map(s => ({ ...s, role: 'plate' })) : r.shown, clash: r.clash.length })
        } catch { meshes.set(key, { shown: [], clash: 0 }) }
        if (!live) return
        bump(n => n + 1)
      }
    })()
    return () => { live = false }
  }, [jobs])
  const loaded = [...jobs.keys()].filter(k => meshes.has(k)).length, ready = loaded === jobs.size

  // Put it all on screen. The old plate stays up until the new one is built.
  const lastPlates = useRef<Stood[]>([]), framed = useRef(false), last = useRef(new Map<string, { shown: Shown[]; w: number; d: number }>())
  const pose = (i: Placed, x = i.x, y = i.y) => { const b = spots.find(s => s.id === i.id)!; return { x, y, turn: i.turn, w: b.w, d: b.d, z: plan && b.grid && plan.plate ? plan.floor : 0 } }
  const draw = () => {
    if (!view || !plan || !plates) return
    if (plateKeys.every(k => meshes.has(k))) lastPlates.current = plates.pieces.flatMap((x, i) => x.at.map(a => ({ shown: meshes.get(plateKeys[i])!.shown, pose: { ...a, z: 0, w: x.size[0], d: x.size[1] }, paint: painter(drawer) })))
    const stood = items.flatMap(i => {
      const m = meshes.get(keyOf(i.design)), b = spots.find(s => s.id === i.id), old = last.current.get(i.id)
      if (!b) return []
      if (m) last.current.set(i.id, { shown: m.shown, w: b.w, d: b.d })
      // While a change is being built, the bin keeps its last shape if that still fits its place.
      return [{ id: i.id, shown: m?.shown ?? (old && Math.abs(old.w - b.w) + Math.abs(old.d - b.d) < 0.01 ? old.shown : []), pose: pose(i), h: b.top, paint: painter(i.design) }]
    })
    view.drawer([drawer.width, drawer.depth, drawer.height], [...lastPlates.current, ...stood])
    if (!framed.current) { framed.current = true; view.look('iso') }
  }
  useEffect(draw, [view, plan, plates, items, loaded]) // eslint-disable-line
  const bad = useMemo(() => new Set(plan?.troubles.map(t => t.id)), [plan])
  useEffect(() => { view?.select(null, sel, bad) }, [view, sel, bad, plan, loaded])
  useEffect(() => { if (menu) setJob(null) }, [menu])

  const at = items.find(i => i.id === sel) ?? null, spot = spots.find(s => s.id === sel)
  const reform = (moved: { id: string; at: Rect }[]) => reshape(core, drawer, items, moved)
  /** Moves an organizer this far. The others make room if they may. */
  const shift = (id: string, dx: number, dy: number) => {
    const { moved, ok } = core.arrange(drawer, spots, id, [dx, dy], link), next = reform(moved), hit = new Set(moved.map(m => m.id))
    const stuck = next.filter(i => hit.has(i.id)).map(i => made(core, i.design)).find(o => typeof o === 'string') as string | undefined
    return { moved, next, ok: ok && !stuck, why: stuck ?? (link ? 'There is no room there.' : 'There is no room there. Turn on “Resize neighbors too” to let the others make room.') }
  }
  /** A hand drifts a little, so a nearly straight drag goes straight. */
  const steady = (a: number, b: number) => Math.abs(a) < Math.min(15, Math.abs(b) * 0.4) ? 0 : a
  const go = (id: string, dx: number, dy: number, tag = '') => {
    const s = shift(id, dx, dy), was = spots.find(b => b.id === id)
    if (!s.ok) { setMessage(s.why); draw(); return }
    setMessage('')
    if (s.moved.length > 1 || (was && outline(was).some((v, k) => Math.abs(v - s.moved[0].at[k]) > 1e-6))) set({ ...p, items: s.next }, tag); else draw()
  }
  const move = (id: string, x: number, y: number, tag = '') => set({ ...p, items: items.map(i => i.id === id ? { ...i, x, y } : i) }, tag)
  const pick = (id: string | null) => { setSel(id); setMessage('') }
  const edit = (id: string) => { const i = items.find(i => i.id === id); if (i) { setMessage(''); set({ ...p, kind: i.design.kind, editing: id }) } }
  const remove = (id: string) => { set({ ...p, items: items.filter(i => i.id !== id) }); setSel(null) }
  const put = (d: Design, name?: string, turn = 0) => {
    const r = add(core, p, d, name, turn)
    if (r) { set(r.p); setSel(r.id); setMessage('') } else setMessage(`No open space fits ${name ?? called(d, p.unit)}. Make room, or make it smaller.`)
  }
  /** Moves an organizer to the first open place in another drawer. */
  const send = (i: Placed, to: string) => {
    if (to === p.at) return
    const r = add(core, openShelf({ ...p, items: items.filter(o => o.id !== i.id) }, to), i.design, i.name, i.turn)
    if (r) { land.current = r.id; setMessage(''); set(r.p) } else setMessage(`There is no open space for it in ${drawers.find(s => s.id === to)?.name}.`)
  }
  const turn = (id: string) => set(spin(core, p, id))
  useEffect(() => {
    if (!view) return
    view.onPick = (_, id) => { pick(id); if (id && pen) setPen(false) }
    view.onOpen = edit
    view.onDrag = (id, dx, dy) => {
      const i = items.find(i => i.id === id), b = spots.find(b => b.id === id)
      if (!i || !b) return null
      const { moved, next, ok } = shift(id, steady(dx, dy), steady(dy, dx)), r = moved[0].at, n = next.find(o => o.id === id)!, same = JSON.stringify(n.design) === keyOf(i.design)
      const ghosts = moved.map((m, k): Ghost => { const o = spots.find(s => s.id === m.id)!; return { id: m.id, rect: m.at, z: pose(items.find(i => i.id === m.id)!).z, h: o.top, ok, real: !k && same, text: k || same ? undefined : sizeText(r) } })
      return { pose: same ? pose(i, r[0], r[1]) : null, ok, ghosts }
    }
    view.onDrop = (id, dx, dy) => { setSel(id); if (spots.some(b => b.id === id)) go(id, steady(dx, dy), steady(dy, dx)); else draw() }
  })
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement, typing = /^(INPUT|SELECT|TEXTAREA)$/.test(t.tagName) && (t as HTMLInputElement).type !== 'checkbox', k = e.key.toLowerCase()
      if (!typing && !e.ctrlKey && !e.metaKey) { if (k === 'b') usePen(true); else if (k === 'v' || (k === 'escape' && pen)) usePen(false) }
      if (typing || !at || !spot) return
      const step = spot.grid && plan?.plate ? drawer.pitch * (spot.half ? 0.5 : 1) : e.shiftKey ? 10 : 1
      const by = { arrowleft: [-step, 0], arrowright: [step, 0], arrowup: [0, step], arrowdown: [0, -step] }[k]
      if (by) {
        e.preventDefault()
        // Off the plate, a nudge is exact. On it, it goes to the next seat.
        if (spot.grid && plan?.plate) go(at.id, by[0], by[1], 'nudge' + at.id); else move(at.id, spot.x + by[0], spot.y + by[1], 'nudge' + at.id)
      } else if (k === 'r' && !e.ctrlKey && !e.metaKey) turn(at.id)
      else if (k === 'delete' || k === 'backspace') { e.preventDefault(); remove(at.id) }
      else if (k === 'd' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); put(at.design, at.name, at.turn) }
      else if (k === 'escape' && !pen) pick(null)
      else if (k === 'enter' && !/^(BUTTON|INPUT)$/.test(t.tagName)) { e.preventDefault(); edit(at.id) }
    }
    addEventListener('keydown', key); return () => removeEventListener('keydown', key)
  })

  const change = (d: Drawer, tag?: string) => {
    if (d.grid !== drawer.grid) return set(regrid(core, p, d.grid), tag)
    try { set(redraw(core, p, d), tag) } catch { set({ ...p, drawer: d }, tag) }
  }
  const s = <K extends keyof Drawer>(k: K) => (v: Drawer[K]) => change({ ...drawer, [k]: v }, 'drawer.' + k)

  type BinDesign = { kind: 'bin' } & Bin
  const own = (): BinDesign => ({ ...design(p, 'bin') as BinDesign, cols: [1], rows: [1], labels: [] })
  const free = !!plan && !plan.plate, bite = p.unit === 'in' ? 25.4 / 16 : 1

  /** A new bin with this outline, in the Bin tab's style. */
  const newBin = (at: Rect): Placed => {
    const o = own()
    const like = (more: Partial<Bin> = {}): Placed => sized(core, drawer, { id: newId(), x: at[0], y: at[1], turn: 0, design: free
      ? { ...o, lip: 'none', lid: o.lid === 'stack' ? 'flat' : o.lid, ...more, base: { ...o.base, kind: 'flat', over: [0, 0, 0, 0] } }
      : { ...o, ...more, base: { ...o.base, kind: 'grid', pitch: drawer.pitch } } }, at)
    // A very small bin may have no room for a scoop or a label tab.
    const full = like()
    return typeof made(core, full.design) === 'string' ? like({ tab: 'none', scoop: false, slope: 0, vents: false, lid: 'none' }) : full
  }
  const sizeText = (r: Rect) => { const f = free ? null : core.fit(drawer, r, true, 0.5); return f ? `${f.cells.join(' × ')} cells${f.over.some(v => v > 0.5) ? ', to the wall' : ''}` : `${show(r[2] - r[0])} × ${show(r[3] - r[1])}` }
  const paint = (from: P2, to: P2 | null, done: boolean): Ghost[] => {
    const o = own(), at = to ? core.draw(drawer, spots, from, to, o.base.clearance, bite) : core.room(drawer, spots, from, o.base.clearance, bed)
    if (!at) { if (done) setMessage(to ? 'Start on open space to draw a bin.' : 'There is no open space here that fits a bin.'); return [] }
    const ok = Math.min(at[2] - at[0], at[3] - at[1]) >= LEAST
    if (done) {
      if (ok) { const n = newBin(at); set({ ...p, items: [...items, n] }); setSel(n.id); setMessage('') } else setMessage(`A bin needs at least ${show(20)} ${p.unit} each way.`)
      return []
    }
    return [{ rect: at, z: plan?.floor ?? 0, h: o.custom_height ? o.height : o.units * 7, ok, text: sizeText(at) }]
  }
  /** The drawer itself, pulled to size. */
  const pull = (next: Drawer, sides: Sides, done: boolean): Ghost[] => {
    if (done) { if (next.width !== drawer.width || next.depth !== drawer.depth || next.height !== drawer.height) change(next); return [] }
    const [w, d] = [next.width, next.depth], x = sides[0] ? drawer.width - w : 0, y = sides[1] ? drawer.depth - d : 0
    return [{ rect: [x, y, x + w, y + d], z: 0, h: next.height, ok: true, open: true, text: [w, d, next.height].map(show).join(' × ') }]
  }
  const take = (r: Altered, tag = '') => { setMessage(r.why); if (r.p !== p) set(r.p, tag) }
  /** A typed width or depth for a tool holder, as it stands in the drawer. */
  const rackSize = (k: 0 | 1, mm: number) => { if (at && spot) { const r = outline(spot), by = mm - (r[k + 2] - r[k]); take(pullRack(core, p, at.id, [false, false, !k, !!k], k ? 0 : by, k ? by : 0), at.id + 'size' + k) } }
  const near = (v: number, lo: number, hi: number) => +Math.min(hi, Math.max(lo, Math.round(v / bite) * bite)).toFixed(3)
  const stretch = (sides: Sides, dx: number, dy: number, done: boolean): Ghost[] => {
    if (!at || !spot) return pull({ ...drawer, width: sides[0] || sides[2] ? near(drawer.width + (sides[0] ? -dx : dx), 50, 3000) : drawer.width, depth: sides[1] || sides[3] ? near(drawer.depth + (sides[1] ? -dy : dy), 50, 3000) : drawer.depth }, sides, done)
    if (at.design.kind !== 'bin') {
      const r = pullRack(core, p, at.id, sides, dx, dy, bite)
      if (done) { take(r); if (r.p === p) draw(); return [] }
      const b = block(core, r.p.items.find(i => i.id === at.id)!, p.unit) ?? spot
      return [{ id: at.id, rect: outline(b), z: pose(at).z, h: b.top, ok: !r.why, text: r.why ? 'No room' : sizeText(outline(b)) }]
    }
    const was = outline(spot), to = was.map((v, k) => v + (k % 2 ? dy : dx)) as Rect
    const moved = core.stretch(drawer, spots, { id: at.id, to, sides, link, step: bite }), next = reform(moved)
    const stuck = next.filter(i => moved.some(m => m.id === i.id)).map(i => made(core, i.design)).find(o => typeof o === 'string') as string | undefined
    if (done) {
      if (stuck) setMessage(stuck); else if (moved.length) { set({ ...p, items: next }); setMessage('') }
      if (stuck || !moved.length) draw()
      return []
    }
    const mine = moved.find(m => m.id === at.id)?.at ?? was
    return [{ id: at.id, at: mine }, ...moved.filter(m => m.id !== at.id)].map((m, k) => { const b = spots.find(s => s.id === m.id)!; return { id: m.id, rect: m.at, z: pose(items.find(i => i.id === m.id)!).z, h: b.top, ok: !stuck, text: k ? undefined : sizeText(m.at) } })
  }
  const lift = (dz: number, done: boolean): Ghost[] => {
    if (!at || !spot) return pull({ ...drawer, height: near(drawer.height + dz, 10, 1000) }, [false, false, false, false], done)
    if (at.design.kind !== 'bin') return []
    const next = lifted(core, at.design, dz, bite), o = made(core, next)
    if (done) { if (typeof o === 'string') { setMessage(o); draw() } else redo(next); return [] }
    return [{ id: at.id, rect: outline(spot), z: pose(at).z, h: typeof o === 'string' ? spot.top : o.top, ok: typeof o !== 'string', text: show(typeof o === 'string' ? spot.top : o.top) }]
  }
  const redo = (d: Design) => { if (at) { set({ ...p, items: items.map(i => i.id === at.id ? { ...i, design: d } : i) }); setMessage('') } }
  /** Changes the selected bin's own settings, and no other bin. */
  const tune = (next: Bin, tag = '') => { if (!at) return; const r = alter(core, p, at.id, { ...next, kind: 'bin' }); setMessage(r.why); if (r.p !== p) set(r.p, tag && at.id + tag) }
  const canSize = at?.design.kind === 'bin' && !!spot
  const roomy = useMemo(() => { try { return sel ? core.grow(drawer, spots, sel) : null } catch { return null } }, [core, drawer, spots, sel, canSize])
  /** Cells under the selected organizer, when it stands on the baseplate. */
  const seat = spot?.grid && plan?.plate && Math.abs(spot.pitch - drawer.pitch) < 0.01 ? core.fit(drawer, outline(spot), spot.half, spot.clearance) : null
  const grows = !!roomy && !!spot && outline(spot).some((v, k) => Math.abs(v - roomy[k]) > 0.1)
  /** Cuts a bin in two across its longer side. */
  const split = (): [Rect, Rect] | null => {
    if (!spot || !canSize) return null
    const r = outline(spot), k = r[2] - r[0] >= r[3] - r[1] ? 0 : 1, a: Rect = [...r], b: Rect = [...r]
    if (seat) {
      const n = Math.floor(seat.cells[k] + 0.01); if (n < 2) return null
      const line = r[k] + seat.over[k] - spot.clearance / 2 + Math.ceil(n / 2) * spot.pitch; a[k + 2] = line - spot.clearance / 2; b[k] = line + spot.clearance / 2
    } else { const mid = (r[k] + r[k + 2]) / 2; a[k + 2] = mid - 0.25; b[k] = mid + 0.25; if (a[k + 2] - a[k] < LEAST) return null }
    return [a, b]
  }
  const halves = split()
  const cut = () => { if (!at || !halves) return; const n = [sized(core, drawer, at, halves[0]), { ...sized(core, drawer, at, halves[1]), id: newId() }]; const no = n.map(i => made(core, i.design)).find(o => typeof o === 'string'); if (no) setMessage(no as string); else set({ ...p, items: items.flatMap(i => i.id === at.id ? n : [i]) }) }
  /** A typed size. `cells` counts from the first cell, and leaves out what reaches past the grid. */
  const exact = (k: 0 | 1, mm: number, cells = false) => { if (!at) return; const r = resize(core, p, at.id, k, mm, { link, cells }); setMessage(r.why); if (r.p !== p) set(r.p, at.id + 'size' + k) }

  onDim.current = (which, mm) => {
    if (which < 3) {
      const key = (['width', 'depth', 'height'] as const)[which], [lo, hi] = which < 2 ? [50, 3000] : [10, 1000]
      if (mm < lo || mm > hi) return setMessage(`A drawer’s ${key} can be ${show(lo)} to ${show(hi)} ${p.unit}.`)
      setMessage(''); change({ ...drawer, [key]: mm })
    } else if (which < 5) { if (canSize) exact((which - 3) as 0 | 1, mm); else rackSize((which - 3) as 0 | 1, mm) }
    else if (at?.design.kind === 'bin') { const next = taller(core, at.design, mm), o = made(core, next); if (typeof o === 'string') setMessage(o); else redo(next) }
  }
  const sizes = [drawer.width, drawer.depth, drawer.height].map(mm => ({ mm, edit: true })).concat(at && spot && !pen ? [...[0, 1].map(k => outline(spot)[k + 2] - outline(spot)[k]), spot.top].map((mm, k) => ({ mm: +mm.toFixed(3), edit: k < 2 || at.design.kind === 'bin' })) : [])
  useEffect(() => { setDims(sizes) }, [JSON.stringify(sizes)]) // eslint-disable-line

  useEffect(() => { if (view) { view.onDraw = paint; view.onStretch = stretch; view.onLift = lift } })
  useEffect(() => { view?.pen(pen); return () => view?.pen(false) }, [view, pen])
  // Grips go around the selected bin, or the drawer when nothing is selected.
  useEffect(() => {
    const top = spot && at ? pose(at).z + spot.top : 0
    if (pen || (at && !spot)) view?.grips(null)
    else if (spot && at) view?.grips(outline(spot), top, canSize); else view?.grips([0, 0, drawer.width, drawer.depth], drawer.height, true)
    view?.mark(spot && at && !pen ? outline(spot) : null, spot && at ? pose(at).z : 0, spot?.top)
    return () => { view?.grips(null); view?.mark(null) }
  }, [view, spot, canSize, plan, pen, drawer]) // eslint-disable-line
  const usePen = (on: boolean) => { setPen(on); setMessage(''); if (on) view?.look('top') }
  const holes = useMemo(() => { try { return { bins: core.fill(drawer, spots, want, p.bin.base.clearance), trays: core.trays(drawer, spots, Math.min(Math.max(...bed), 250)) } } catch { return { bins: [], trays: [] } } }, [core, drawer, spots, want, bed[0], bed[1], p.bin.base.clearance]) // eslint-disable-line
  const cover = useMemo(() => { try { return free ? core.cover(drawer, spots, about, bed) : [] } catch { return [] } }, [core, drawer, spots, about, free, bed[0], bed[1]]) // eslint-disable-line
  const fillFree = () => { set({ ...p, items: [...items, ...cover.map(newBin)] }); setSel(null) }
  const close = () => { const n = closeGaps(core, p, bed); if (n === p) setMessage(free ? 'There are no small gaps to close.' : 'Nothing more can reach a wall.'); else { set(n); setMessage('') } }
  const fill = () => {
    const base = { ...own().base, kind: 'grid' as const, pitch: drawer.pitch }
    const next = holes.bins.map((b): Placed => ({ id: newId(), x: b.x, y: b.y, turn: 0, design: { ...own(), nx: b.w, ny: b.d, base } }))
    set({ ...p, items: [...items, ...next] }); setSel(null)
  }
  const trays = () => {
    const next = holes.trays.map((b): Placed => ({
      id: newId(), x: b.x, y: b.y, turn: 0,
      design: { ...own(), width: b.w, depth: b.d, custom_height: true, height: own().custom_height ? own().height : own().units * 7, lip: 'none', lid: 'none', tab: 'none', scoop: false, slope: 0, base: { ...own().base, kind: 'flat' } },
    }))
    set({ ...p, items: [...items, ...next] }); setSel(null)
  }

  // Checks that need the finished shapes.
  const big = useMemo(() => {
    const seen = new Map<string, string>()
    for (const i of items) { const k = keyOf(i.design), m = meshes.get(k); if (m && !seen.has(k)) for (const t of tooBig(m.shown.map(s => s.role === 'print' ? { ...s, name: i.name || called(i.design, p.unit) } : s), p.printer, i.design.kind === 'bin' && i.design.lid === 'flat', v => `${show(v)} ${p.unit}`)) seen.set(k, t) }
    return [...new Set(seen.values())]
  }, [items, loaded, p.printer, p.unit]) // eslint-disable-line
  const broken = items.flatMap(i => { const o = made(core, i.design), m = meshes.get(keyOf(i.design)), n = i.name || called(i.design, p.unit); return typeof o === 'string' ? [{ id: i.id, t: `${n}: ${o}` }] : m?.clash ? [{ id: i.id, t: `Some tools don’t fit in ${n}. Edit it to see which` }] : m && !m.shown.length ? [{ id: i.id, t: `${n} could not be drawn` }] : [] })
  const lame = new Set(plan?.plate ? plan.troubles.filter(t => /flat bottom|is made for/.test(t.text)).map(t => t.id) : [])
  const troubles = [...broken, ...plan?.troubles.map(t => ({ id: t.id, t: t.text })) ?? []]
  const told = troubles.filter((t, i) => troubles.findIndex(o => o.t === t.t) === i)

  /** Every different design in a drawer, and where each copy goes. */
  const used = (q: Project, one: boolean, drawer?: string): Used[] => {
    const all = new Map<string, Used>(), plates = core.plates(q.drawer, bed), spots = blocks(core, q), plan = core.plan(q.drawer, spots)
    plates.pieces.forEach((x, i) => all.set('plate' + i, { drawer, name: plates.pieces.length > 1 ? `Baseplate ${String.fromCharCode(65 + i % 26)}` : 'Baseplate', parts: x.parts, size: x.size, flipLid: false, paint: painter(q.drawer), at: x.at.map(a => matrix(a.x, a.y, 0, a.turn, x.size[0], x.size[1])) }))
    for (const i of q.items) {
      const shown = one ? plain(i.design) : i.design, o = made(core, shown), k = JSON.stringify(shown), b = spots.find(s => s.id === i.id), name = i.name || called(i.design, p.unit)
      if (typeof o === 'string' || !b) throw new Error(`${drawer ? drawer + ', ' : ''}${name}: ${o}`)
      const m = matrix(i.x, i.y, b.grid && plan.plate ? plan.floor : 0, i.turn, b.w, b.d), u = all.get(k)
      if (u) u.at.push(m); else all.set(k, { drawer, name, parts: o.parts, size: o.size, swap: o.swap, rim: o.rim, base: o.base, paint: painter(i.design), flipLid: i.design.kind === 'bin' && i.design.lid === 'flat', at: [m] })
    }
    return [...all.values()]
  }
  const run = async (k: DrawerKind) => {
    const name = { '3mf': '3MF folder', prusa: '3MF folder', stl: 'STL folder', step: 'STEP' }[k]
    setJob({ busy: 'Starting' })
    try {
      const all = every && k !== 'step' && drawers.length > 1, one = k === 'stl'
      const r = await packDrawer(all ? drawers.flatMap(s => used(openShelf(p, s.id), one, s.name)) : used(p, one), k, busy => setJob({ busy }))
      const file = all ? `toolcrib-${drawers.length}-drawers` : `toolcrib-${slug(here.name)}-${Math.round(drawer.width)}x${Math.round(drawer.depth)}`
      if (r.ok && r.data) k === 'step' ? download(file + '.step', r.data as string, 'model/step') : download(`${file}-${k}.zip`, r.data as BlobPart, 'application/zip')
      setJob({ checks: r.checks, ok: r.ok, name })
    } catch (e) { setJob({ checks: [{ ok: false, text: (e as Error).message }], ok: false, name }) }
  }

  const step = drawer.half ? 0.5 : 1, most = (size: number) => Math.floor(((size - 2 * drawer.gap) / drawer.pitch + 1e-9) / step) * step
  const cells = (l: number[]) => l.reduce((a, b) => a + b, 0), sheets = plates?.pieces.reduce((n, x) => n + x.at.length, 0) ?? 0
  const setPrinter = (printer: Project['printer'], t: string) => set(printing(p, printer), t)

  const bin = at?.design.kind === 'bin' ? at.design : null
  const shape = at && made(core, at.design)
  const hues = at && shape && typeof shape !== 'string' && <ColorFields key={'hues' + at.id} value={at.design} zones={shape.zones} usual={at.design.base.kind === 'grid' ? 4.75 : 3} {...L} spools={spools(shape.parts.map(q => ({ zone: q.zone, color: shade(at.design, q.zone) })))}
    set={(v, t) => set({ ...p, items: items.map(i => i.id === at.id ? { ...i, design: v } : i) }, t && at.id + t)} />
  // One look for the whole drawer.
  const sections = (d: Design) => { const o = made(core, d); return typeof o === 'string' ? [] : o.zones }, plated = drawer.grid
  const everything = <Section title="Colors" open sum="For everything here">
    <Schemes bare={!hue(drawer, 'body') && items.every(i => sections(i.design).every(z => !hue(i.design, z)))} on={q => (!plated || wears(drawer, q, ['body'])) && (plated || items.length > 0) && items.every(i => wears(i.design, q, sections(i.design)))}
      pick={q => set({ ...p, drawer: dressed(drawer, q, []), items: items.map(i => ({ ...i, design: dressed(i.design, q, sections(i.design)) })) })} clear={() => set({ ...p, drawer: plain(drawer), items: items.map(i => ({ ...i, design: plain(i.design) })) })} />
    {plated && <div className="hues"><Swatches root label="Baseplate" value={hue(drawer, 'body')} open={plateHue} toggle={() => setPlateHue(!plateHue)} set={(hex, t) => set({ ...p, drawer: tint(drawer, 'body', hex) }, t && 'plate.hue')} /></div>}
    <p className="mut sm">A scheme colors everything in this drawer. Select one organizer to change its own colors.</p>
  </Section>
  const filled = () => { try { const all = every && drawers.length > 1; return spoolsOf(all ? drawers.flatMap(q => used(openShelf(p, q.id), false, q.name)) : used(p, false)) } catch { return [] } }
  const where = at && spot && <>
    {drawers.length > 1 && <Pick label="Drawer" value={p.at} set={id => send(at, id)} options={drawers.map(s => [s.id, s.name])} hint="Moves it to another drawer" />}
    <Length label="From left" mm={spot.x} {...L} max={3000} set={v => seat ? go(at.id, v - spot.x, 0) : move(at.id, v, spot.y)} />
    <Length label="From front" mm={spot.y} {...L} max={3000} set={v => seat ? go(at.id, 0, v - spot.y) : move(at.id, spot.x, v)} />
  </>

  return <>
    {planned.error && <p className="stop" role="alert"><Icon n="warn" />{planned.error}</p>}
    {!planned.error && !loaded && jobs.size > 0 && <p className="stop">Loading the geometry engine</p>}

    <div className="bar tools" role="toolbar" aria-label="Edit the drawer">
      <div className="seg"><button type="button" aria-pressed={!pen} title="Select, move and resize (V)" onClick={() => usePen(false)}>Move</button><button type="button" aria-pressed={pen} title="Draw bins on open space (B)" onClick={() => usePen(true)}>Draw bins</button></div>
      {at && <button type="button" className="btn p" title="Show only this one, with every setting (Enter, or double-click it)" onClick={() => edit(at.id)}>{bin ? 'Edit alone' : 'Edit'}</button>}
      {at && spot && <button type="button" className="btn" disabled={canSize ? !grows : !roomy} title={canSize ? 'Grow into the open space around it' : 'As wide as the open space or your printer allows, and only as deep as the tools need'} onClick={() => { if (!roomy) return; if (canSize) set({ ...p, items: reform([{ id: at.id, at: roomy }]) }); else take(spread(core, p, at.id, roomy)) }}>{canSize ? 'Grow' : 'Fit width'}</button>}
      {canSize && <><button type="button" className="btn" disabled={!halves} title="Cut it into two bins" onClick={cut}>Split</button></>}
      {pen && !at && <span>Drag across open space to draw a bin, or click to fill it</span>}
    </div>

    <aside className="card left" aria-label="In this drawer">
      <h2>{here.name}<span className="num">{items.length}</span></h2>
      <div className="scroll">
        <div className="sec">
          <div className="seg" role="group" aria-label="Layout"><button type="button" aria-pressed={drawer.grid} onClick={() => change({ ...drawer, grid: true })}>Gridfinity grid</button><button type="button" aria-pressed={!drawer.grid} onClick={() => change({ ...drawer, grid: false })}>Any size</button></div>
          <p className="mut sm">{drawer.grid ? 'Bins lock onto a baseplate, in whole cells. Drag one to a wall and it fills the edge.' : 'No baseplate. Flat bins of any size can fill the drawer wall to wall.'}</p>
          <Check label="Resize neighbors too" on={link} set={setLink} hint="When you move or resize something, the bins around it shrink, grow or trade places" />
        </div>
        <div className="sec">
          <span className="mut">Add to {here.name} what is on a tab now</span>
          <div className="puts">{(Object.keys(kindName) as DesignKind[]).filter(k => k !== 'rail').map(k => { const d = design(p, k); return <button type="button" key={k} title={`Add ${called(d, p.unit)}`} onClick={() => put(d)}><Icon n={k} s={16} /><b>{kindName[k]}</b><span>{called(d, p.unit)}</span><Icon n="plus" s={14} /></button> })}</div>
        </div>
        {plan?.plate && <div className="sec">
          <Count label="Fill bins, cells wide" value={want[0]} set={v => setWant([v, want[1]])} min={1} max={6} />
          <Count label="Fill bins, cells deep" value={want[1]} set={v => setWant([want[0], v])} min={1} max={6} />
          <button type="button" className="btn" disabled={!holes.bins.length} onClick={fill}>{holes.bins.length ? `Fill open cells with ${holes.bins.length} bin${holes.bins.length > 1 ? 's' : ''}` : 'No open cells left'}</button>
          {items.length > 0 && <button type="button" className="btn" title="Stretch what stands at the edge of the grid to the drawer walls" onClick={close}>Stretch to the walls</button>}
          {holes.trays.length > 0 && <button type="button" className="btn" onClick={trays}>Fill open edges with {holes.trays.length} tray{holes.trays.length > 1 ? 's' : ''}</button>}
        </div>}
        {free && <div className="sec">
          <Length label="Typical width" mm={about[0]} {...L} set={v => setAbout([v, about[1]])} min={20} max={600} />
          <Length label="Typical depth" mm={about[1]} {...L} set={v => setAbout([about[0], v])} min={20} max={600} />
          <button type="button" className="btn" disabled={!cover.length} onClick={fillFree}>{cover.length ? `Fill open space with ${cover.length} bin${cover.length > 1 ? 's' : ''}` : 'No open space left'}</button>
          {items.length > 0 && <button type="button" className="btn" title="Stretch bins into gaps too narrow for a new bin" onClick={close}>Close small gaps</button>}
        </div>}
        {items.length ? <ul className="list" aria-label="Organizers">{items.map(i => <li key={i.id}><button type="button" aria-pressed={i.id === sel} onClick={e => { if (e.detail < 2) pick(i.id === sel ? null : i.id) }} onDoubleClick={() => edit(i.id)}>
          <Icon n={i.design.kind} s={16} /><span>{i.name || called(i.design, p.unit)}</span>{troubles.some(t => t.id === i.id) ? <Icon n="warn" s={15} /> : <small>{place(i)}</small>}</button></li>)}</ul>
          : <p className="sec mut">The drawer is empty. Set its inside size on the right. Then draw bins, or add organizers and drag them into place.</p>}
        {items.length > 1 && <div className="sec"><button type="button" className="link" onClick={() => { set({ ...p, items: [] }); setSel(null) }}>Remove all</button></div>}
      </div>
    </aside>

    <aside className="card right" aria-label="Settings">
      <h2>{at ? <>{bin ? 'Bin' : 'Organizer'}<button type="button" className="link" title="Select nothing (Esc)" onClick={() => pick(null)}>Drawer settings</button></> : here.name}</h2>
      <div className="scroll">
        {at && <div className="sec">
          <Name p={p} i={at} set={set} />
          <div className="adds"><button type="button" className="btn p" title={`Show ${bin ? 'only this bin' : 'only this one'}, with every setting (Enter, or double-click it)`} onClick={() => edit(at.id)}>{bin ? 'Edit alone' : 'Edit'}</button><button type="button" className="btn" title="Turn (R)" disabled={!spot} onClick={() => turn(at.id)}>Turn</button><button type="button" className="btn" title="Copy (Ctrl+D)" disabled={!spot} onClick={() => put(at.design, at.name, at.turn)}>Copy</button><button type="button" className="btn" title="Remove (Delete)" onClick={() => remove(at.id)}>Remove</button></div>
          {!bin && spot && <>{where}
            {([0, 1] as const).map(k => <Length key={k} label={k ? 'Depth' : 'Width'} mm={+(outline(spot)[k + 2] - outline(spot)[k]).toFixed(3)} {...L} set={v => rackSize(k, v)} min={15} max={1000} hint="The rows rearrange to fit" />)}
            <p className="f"><span>Height with tools</span><span className="num end">{show(spot.top)}</span></p></>}
        </div>}
        {at && !bin && hues}
        {bin && <Folds value={folds}>
          {spot && <Section title="Size" sum={[...[0, 1].map(k => outline(spot)[k + 2] - outline(spot)[k]), spot.top].map(show).join(' × ')}>
            {seat ? ([0, 1] as const).map(k => <Count key={k} label={k ? 'Depth, cells' : 'Width, cells'} value={seat.cells[k]} set={n => exact(k, n * spot.pitch - spot.clearance, true)} min={spot.half ? 0.5 : 1} max={20} step={spot.half ? 0.5 : 1} />)
              : ([0, 1] as const).map(k => <Length key={k} label={k ? 'Depth' : 'Width'} mm={+(outline(spot)[k + 2] - outline(spot)[k]).toFixed(3)} {...L} set={v => exact(k, v)} min={15} max={1000} />)}
            {seat && seat.over.some(v => v > 0.5) && <p className="mut sm">Reaches past the grid to the drawer wall.</p>}
            <BinHeight value={bin} set={tune} {...L} />
          </Section>}
          {spot && <Section title="Place" sum={`${show(spot.x)}, ${show(spot.y)}`}>{where}</Section>}
          {at!.turn > 0 && <p className="sec mut sm">This bin is turned {at!.turn * 90}°. Front, back, left and right below are its own sides, before turning.</p>}
          {hues}
          <BinInside value={bin} set={tune} {...L} />
          <BinOutside sized value={bin} set={tune} {...L} />
        </Folds>}
        {!at && <div className="sec">
          <label className="f"><span>Name</span><span className="in"><Entry text label="Drawer name" value={here.name} parse={t => t.trim() && t.length <= 60} onDone={t => set({ ...p, drawers: drawers.map(s => s.id === p.at ? { ...s, name: t.trim() } : s) })} /></span></label>
          <div className="adds"><button type="button" className="btn" title="Start another drawer with a copy of everything in this one" onClick={() => set(newShelf(p, true))}>Copy drawer</button><button type="button" className="btn" disabled={drawers.length < 2} title={drawers.length < 2 ? 'A project keeps at least one drawer' : 'Undo brings it back'} onClick={() => set(dropShelf(p))}>Delete drawer</button></div>
        </div>}
        {!at && everything}
        {!at && <><Section title="Inside the drawer" open sum={`${show(drawer.width)} × ${show(drawer.depth)}`}>
          <Length label="Width" mm={drawer.width} {...L} set={s('width')} min={50} max={3000} />
          <Length label="Depth" mm={drawer.depth} {...L} set={s('depth')} min={50} max={3000} />
          <Length label="Height" mm={drawer.height} {...L} set={s('height')} min={10} max={1000} />
          <p className="mut sm">Measure width at the front, middle and back, and enter the smallest.</p>
          <Length label="Gap at each wall" mm={drawer.gap} {...L} set={s('gap')} max={10} />
          <Length label="Space above tools" mm={drawer.above} {...L} set={s('above')} max={200} />
          <Length label="Corner radius" mm={drawer.corner} {...L} set={s('corner')} max={100} />
        </Section>
        <Section title="Baseplate" open sum={plan?.plate ? `${cells(plan.cols)} × ${cells(plan.rows)}` : 'None'}>
          <Check label="Gridfinity baseplate" on={drawer.grid} set={s('grid')} />
          {drawer.grid && <>
            <Pick label="Style" value={drawer.style} set={s('style')} options={[['open', 'Light, open'], ['floor', 'Closed floor'], ['magnets', 'Magnets']]} />
            {drawer.style !== 'open' && <Check label="Magnet pockets underneath" on={drawer.under} set={s('under')} hint="One in each corner cell of every piece, to hold the plate to a steel drawer" />}
            {(drawer.style === 'magnets' || drawer.style !== 'open' && drawer.under) && <MagnetSize feet d={drawer.magnet_d} h={drawer.magnet_h} set={(magnet_d, magnet_h, t) => change({ ...drawer, magnet_d, magnet_h }, 'drawer.' + t)} {...L} />}
            {drawer.style !== 'open' && !drawer.under && <Check label="Screw holes" on={drawer.screws} set={s('screws')} hint="Flat-head holes in the corner cells of each piece" />}
            {plan?.plate && <>
              <Count label="Cells across" value={cells(plan.cols)} set={v => s('cols')(v >= most(drawer.width) ? 0 : v)} min={step} max={most(drawer.width)} step={step} />
              <Count label="Cells deep" value={cells(plan.rows)} set={v => s('rows')(v >= most(drawer.depth) ? 0 : v)} min={step} max={most(drawer.depth)} step={step} />
            </>}
            <Check label="Half cells at the edge" on={drawer.half} set={s('half')} hint="Uses leftover space of half a cell or more" />
            <Check label="Extend plate to the walls" on={drawer.fill} set={s('fill')} hint="Stops the plate sliding. Turn it off to put trays in the open edges" />
            <Pick label="Side to side" value={drawer.align_x} set={s('align_x')} options={[['left', 'Left'], ['center', 'Center'], ['right', 'Right']]} />
            <Pick label="Front to back" value={drawer.align_y} set={s('align_y')} options={[['front', 'Front'], ['center', 'Center'], ['back', 'Back']]} />
            <Length label="Grid size" mm={drawer.pitch} {...L} set={s('pitch')} min={30} max={100} hint="Standard Gridfinity is 42 mm" />
          </>}
        </Section></>}
      </div>
      <section className="checks" aria-label="Checks" aria-live="polite">
        {message && <Line n="warn" t={message} />}
        {told.slice(0, 12).map(t => <Line key={t.id + t.t} n="warn" t={t.t} onClick={() => pick(t.id)} />)}
        {told.length > 12 && <Line n="warn" t={`And ${told.length - 12} more`} />}
        {lame.size > 0 && <button type="button" className="btn" onClick={() => set(footed(core, p, lame))}>Give {lame.size === 1 ? 'it' : 'them'} feet for this grid</button>}
        {items.length > 0 && !troubles.length && plan && <Line n="ok" t="Everything fits with nothing overlapping" />}
        {ready && (big.length ? big.map(t => <Line key={t} n="warn" t={t} />) : <Line n="ok" t="Every piece fits your printer" />)}
        {items.some(i => i.design.base.kind === 'grid' && i.design.base.over.some(v => v > 0.5)) && <Line n="info" t="Bins that reach past the grid to a wall need supports under that edge when printed" />}
        {[...plan?.notes ?? [], ...plates?.notes ?? []].map(n => <Line key={n.text} n={n.level} t={n.text} />)}
      </section>
    </aside>

    <footer>
      <span>Drawer <b className="num">{[drawer.width, drawer.depth, drawer.height].map(show).join(' × ')} {p.unit}</b></span>
      <span>Space used <b className="num">{((plan?.used ?? 0) * 100).toFixed(1)}%</b></span>
      <span>Organizers <b className="num">{items.length}</b></span>
      <span>Baseplate pieces <b className="num">{sheets}</b></span>
      <span className="end">{ready ? '' : `Drawing ${loaded} of ${jobs.size}`}</span>
    </footer>

    {menu && <Sheet options={[['3mf', '3MF', 'Folder for Bambu Studio and OrcaSlicer, with colors'], ['prusa', '3MF', 'Folder for PrusaSlicer, with colors'], ['stl', 'STL', 'Folder for any slicer, in one color'], ['step', 'STEP', 'The open drawer in one CAD file']]} ready={ready && !broken.length && jobs.size > 0} run={k => void run(k)} job={job}
      close={() => setMenu(false)} printer={p.printer} setPrinter={setPrinter} {...L}>
      {drawers.length > 1 && <Check label={`All ${drawers.length} drawers, in folders`} on={every} set={setEvery} hint="For 3MF and STL. STEP holds the open drawer" />}
      <SpoolList spools={filled()} />
    </Sheet>}
  </>

  function place(i: Placed) {
    const b = block(core, i, p.unit)
    if (!b) return ''
    const [w, d] = i.turn % 2 ? [b.d, b.w] : [b.w, b.d], n = (v: number) => Math.round((v + b.clearance) / b.pitch * 2) / 2
    if (b.grid && i.design.kind === 'bin') return (i.turn % 2 ? [i.design.ny, i.design.nx] : [i.design.nx, i.design.ny]).join(' × ')
    return b.grid ? `${n(w)} × ${n(d)}` : `${show(w)} × ${show(d)}`
  }
}
