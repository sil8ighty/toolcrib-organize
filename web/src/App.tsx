import { useCallback, useEffect, useMemo, useReducer, useRef, useState } from 'react'
import { BoxMode, shapes } from './BoxMode.tsx'
import { modern } from './colors.ts'
import { DesignMode } from './DesignMode.tsx'
import { DrawerMode } from './DrawerMode.tsx'
import { Drawers } from './Drawers.tsx'
import type { Core } from './engine/core.ts'
import { Icon } from './fields.tsx'
import { Looks } from './looks.tsx'
import { FoamMode } from './foam/FoamMode.tsx'
import { packPics, unpackPics } from './foam/pics.ts'
import { lettering } from './logo.ts'
import { Callout, download, type Dim } from './shared.tsx'
import { design, fmt, fromSet, history, made, seriesNamed, type DesignKind, type Kind, type Placed, type Project, type Shelf, type Unit } from './state.ts'
import { Viewport, type ViewOptions } from './viewport.ts'

const KEY = 'toolcrib-organizer'
const kinds: [Kind, string][] = [['drawer', 'Drawers'], ['bin', 'Bin'], ['box', 'Boxes'], ['socket', 'Sockets'], ['wrench', 'Wrenches'], ['collet', 'Collets'], ['cutter', 'Cutters'], ['hand', 'Hand tools'], ['slant', 'Slanted rack'], ['rail', 'Tool rail'], ['steps', 'Stepped stand'], ['foam', 'Foam']]

/** Whether the last project couldn't be read when the app opened. */
let unread = false

function start(core: Core): Project {
  const { bin, rack: plain, drawer, foam, box } = core.defaults(), rack = { ...plain, base: { ...plain.base, kind: 'grid' as const } }, sets = core.tools(), of = (id: string) => sets.find(s => s.id === id)!
  const fresh: Project = {
    kind: 'drawer', editing: null, foam, box, drawer, items: [], drawers: [{ id: '1', name: 'Drawer 1', drawer, items: [] }], at: '1', unit: 'mm', printer: [256, 256, 256], bin: { ...bin, nx: 3, ny: 2, cols: [1, 1, 1], labels: ['M4', 'M5', 'M6'] },
    socket: { ...fromSet(of('wright-q38std-metric'), rack), lines: 2, step: 0 },
    wrench: { ...fromSet(of('wright-comb-metric'), rack), gap: 5 }, collet: { ...fromSet(of('er20-metric'), rack), lines: 2, gap: 5 },
    cutter: { ...fromSet(of('mill-carbide-inch'), rack), seat: 20, by_group: true },
    hand: { ...rack, fit: 1, gap: 2, sizes: [['PH1', 'small'], ['PH2', 'medium'], ['PH0', 'small'], ['1/4', 'medium'], ['3/16', 'small'], ['5/16', 'medium']].map(([size, form]) => ({ size, form, pins: {} })) },
    slant: { ...rack, lean_deg: 25, sizes: ['Side cut', 'Needle', 'Slip', 'Lineman', 'Crimp'].map(size => ({ size, pins: { width: { v: 24 } } })) },
    rail: { ...plain, hang: 'screws', fit: 1, gap: 6, seat: 14, sizes: [['PH1', 'small'], ['PH2', 'medium'], ['1/4', 'medium'], ['Pliers', 'pliers'], ['Cutters', 'cut']].map(([size, form]) => ({ size, form, pins: {} })) },
    steps: { ...plain, fit: 0.6, gap: 4, lines: 3, step: 18, label_turn: 'across', label_size: 5, sizes: [['PH1', 'bit'], ['PH2', 'bit'], ['T20', 'bit'], ['T25', 'bit'], ['H4', 'bit'], ['PH00', 'precision'], ['PH0', 'precision'], ['Pen', 'pen'], ['Pen', 'pen'], ['Marker', 'marker']].map(([size, form]) => ({ size, form, pins: {} })) },
  }
  fresh.wrench.sizes = fresh.wrench.sizes.filter(r => +r.size >= 8 && +r.size <= 19)
  // A few groups, to show how quantities work.
  const some: Record<string, number> = { '1/4': 8, '3/8': 6, '1/2': 5 }
  fresh.cutter.sizes = fresh.cutter.sizes.filter(r => some[r.size]).map(r => ({ ...r, qty: some[r.size] }))
  try {
    const text = localStorage.getItem(KEY) ?? '', p = open(core, text, fresh), feet = <T extends Project['socket']>(r: T): T => ({ ...r, base: { ...r.base, kind: 'grid' } })
    // Holders used to start out flat, so the ones left on the tabs get feet once. Those in drawers stay as they are.
    return JSON.parse(text).version >= 4 ? p : { ...p, socket: feet(p.socket), wrench: feet(p.wrench), collet: feet(p.collet), cutter: feet(p.cutter) }
  } catch {
    // Whatever couldn't be read is kept, so starting fresh never loses it.
    const text = localStorage.getItem(KEY)
    if (text) try { localStorage.setItem(KEY + '-unread', text); unread = true } catch { /* no room for a copy */ }
    return fresh
  }
}

/** Reads a saved project, filling anything missing and refusing nonsense. */
function open(core: Core, text: string, base: Project): Project {
  let f; try { f = JSON.parse(text) } catch { throw new Error('That is not an Organizer file') }
  if (f?.app !== 'toolcrib-organizer' || !f.project) throw new Error('That is not an Organizer file')
  const q = f.project, merge = <T extends { base: object }>(a: T, b?: Partial<T>): T => ({ ...a, ...modern(b), base: { ...a.base, ...b?.base } })
  const dress = <T extends { texture: object }>(a: T, b?: Partial<T>): T => ({ ...a, ...b, texture: { ...a.texture, ...b?.texture } })
  const damaged = new Error('That file is damaged'), fresh = core.defaults()
  const p: Project = { ...base, items: [], editing: null, ...q, bin: merge(base.bin, q.bin), socket: merge(base.socket, q.socket), wrench: merge(base.wrench, q.wrench), collet: merge(base.collet, q.collet), cutter: merge({ ...base.cutter, ...(q.cutter ? { by_group: false } : {}) }, q.cutter), hand: merge(base.hand, q.hand), slant: merge(base.slant, q.slant), rail: merge(base.rail, q.rail), steps: merge(base.steps, q.steps), drawer: { ...base.drawer, ...modern(q.drawer) }, foam: { ...fresh.foam, ...q.foam }, box: { ...fresh.box, ...modern(q.box), canister: dress(fresh.box.canister, q.box?.canister), tipout: dress(fresh.box.tipout, q.box?.tipout), case: dress(fresh.box.case, q.box?.case), chest: dress(fresh.box.chest, q.box?.chest) } }
  // Collets are labeled by grip size now, so an old list of series starts over.
  if (Array.isArray(p.collet.sizes) && seriesNamed(p.collet)) { const s = core.tools().find(s => s.id === 'er20-metric')!; p.collet = fromSet(s, p.collet) }
  if (!kinds.some(k => k[0] === p.kind) || !['mm', 'in'].includes(p.unit) || p.printer?.length !== 3 || !p.printer.every(v => v >= 50 && v <= 2000) || !Array.isArray(p.items)) throw damaged
  // Every design must at least be readable by the core. A design problem is fine.
  const readable = (o: ReturnType<typeof made>) => { if (typeof o === 'string' && /invalid type|missing field|expected|unknown/.test(o)) throw damaged }
  for (const [k] of kinds) if (k !== 'drawer' && k !== 'foam' && k !== 'box') readable(made(core, design({ ...p, kind: k, editing: null }, k as DesignKind)))
  const checked = (list: Placed[]) => { const ids = new Set<string>(); return list.map((i: Placed) => {
    if (typeof i?.id !== 'string' || ids.has(i.id) || ![i.x, i.y].every(Number.isFinite) || ![0, 1, 2, 3].includes(i.turn) || (i.name !== undefined && typeof i.name !== 'string') || !i.design) throw damaged
    ids.add(i.id); readable(made(core, i.design))
    // Older files don't have the newest settings.
    const design = (i.design.kind === 'bin' ? merge(fresh.bin, i.design) : merge(fresh.rack, i.design)) as Placed['design']
    return { id: i.id, design, x: i.x, y: i.y, turn: i.turn, ...(i.name ? { name: i.name.slice(0, 60) } : {}) }
  }) }
  const sound = (d: Project['drawer']) => { try { core.plan(d, []) } catch { throw damaged } return d }
  p.items = checked(p.items); sound(p.drawer)
  try { core.foam(p.foam) } catch { throw damaged }
  if (!shapes.some(s => s[0] === p.box.shape)) throw damaged
  for (const [shape] of shapes) try { core.build({ kind: 'box', ...p.box, shape }) } catch (e) { readable((e as Error).message) }
  // Older files have one drawer and no list of them.
  if (!Array.isArray(q.drawers)) { p.drawers = [{ id: '1', name: 'Drawer 1', drawer: p.drawer, items: p.items }]; p.at = '1' }
  else {
    const seen = new Set<string>()
    p.drawers = q.drawers.map((s: Shelf) => {
      if (typeof s?.id !== 'string' || seen.has(s.id) || typeof s.name !== 'string' || !Array.isArray(s.items)) throw damaged
      seen.add(s.id)
      return { id: s.id, name: s.name.slice(0, 60), drawer: sound({ ...fresh.drawer, ...modern(s.drawer) }), items: checked(s.items) }
    })
    if (!seen.has(p.at)) throw damaged
  }
  if (p.kind === 'drawer' || p.kind === 'foam' || p.kind === 'box' || p.items.find(i => i.id === p.editing)?.design.kind !== p.kind) p.editing = null
  return p
}

/** The open drawer is already in the project, so the list needn't hold it twice. */
const save = (p: Project, pics?: Record<string, string>) => JSON.stringify({ app: 'toolcrib-organizer', version: 4, ...(pics && Object.keys(pics).length ? { pics } : {}), project: { ...p, drawers: p.drawers.map(s => s.id === p.at ? { ...s, items: [] } : s) } })

/** A project file carries the pictures of its traced tools too. */
const keep = async (p: Project) => download('organizer.toolcrib.json', save(p, await packPics(p.foam.tools.flatMap(t => t.pic ? [t.pic.id] : []))), 'application/json')

export function App({ core }: { core: Core }) {
  const [h, act] = useReducer(history, undefined, () => ({ past: [], now: start(core), next: [], tag: '', at: 0 })), p = h.now
  const set = useCallback((next: Project, tag = '') => act({ do: 'set', next, tag }), [])
  const sets = useMemo(() => core.tools(), [core]), looks = useMemo(() => core.samples(), [core])
  const read = useCallback((t: string, u: Unit) => { try { return core.length(t, u) } catch { return null } }, [core])
  const show = useCallback((v: number) => fmt(v, p.unit, p.unit === 'in' ? 3 : 1), [p.unit])
  const [dark, setDark] = useState(() => (localStorage.getItem(KEY + '-theme') ?? (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark')) === 'dark')
  const [opts, setOpts] = useState<ViewOptions>({ tools: true, edges: true, section: false, sizes: true })
  const [menu, setMenu] = useState(false), [message, setMessage] = useState(() => unread ? 'Your last project couldn’t be read, so this is a new one. Open a saved project file to go back to it. This browser also keeps a copy.' : ''), [flat, setFlat] = useState(true)
  useEffect(() => { const t = setTimeout(() => { try { localStorage.setItem(KEY, save(p)) } catch { setMessage('This browser is out of storage, so changes are no longer kept. Save a project file.') } }, 300); return () => clearTimeout(t) }, [p])

  const host = useRef<HTMLDivElement>(null), tags = [0, 1, 2, 3, 4, 5].map(() => useRef<HTMLSpanElement>(null)), [view, setView] = useState<Viewport | null>(null)
  useEffect(() => { setView(new Viewport(host.current!, tags.map(t => t.current!))) }, []) // eslint-disable-line
  useEffect(() => { document.documentElement.dataset.theme = dark ? 'dark' : 'light'; localStorage.setItem(KEY + '-theme', dark ? 'dark' : 'light'); view?.theme(dark) }, [dark, view])
  useEffect(() => { view?.set(opts) }, [opts, view])
  const [dims, setDims] = useState<Dim[]>([]), onDim = useRef<(which: number, mm: number) => void>(() => {})
  useEffect(() => { view?.label(tags.map((_, i) => !!dims[i])) }, [view, dims]) // eslint-disable-line

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      const typing = /^(INPUT|SELECT|TEXTAREA)$/.test((e.target as HTMLElement).tagName) && (e.target as HTMLInputElement).type !== 'checkbox', mod = e.ctrlKey || e.metaKey, k = e.key.toLowerCase()
      if (k === 'escape') setMenu(false)
      if (mod && k === 's') { e.preventDefault(); void keep(p) }
      if (typing) return
      if (mod && k === 'z') { e.preventDefault(); act({ do: e.shiftKey ? 'redo' : 'undo' }) }
      else if (mod && k === 'y') { e.preventDefault(); act({ do: 'redo' }) }
      else if (!mod && k === 'f') view?.look('keep')
      else if (!mod && k === '1') view?.look('iso')
      else if (!mod && k === '2') view?.look('top')
      else if (!mod && k === '3') view?.look('front')
      else if (!mod && k === '4') view?.look('bottom')
    }
    addEventListener('keydown', key); return () => removeEventListener('keydown', key)
  }, [p, view])

  const load = async (f?: File) => { if (f) try { const t = await f.text(), next = open(core, t, p); await unpackPics(JSON.parse(t).pics); set(next); setMessage('') } catch (e) { setMessage((e as Error).message) } }
  const land = useRef<string | null>(null)
  const mode = { core, p, set, view, read, show, menu, setMenu, message, setMessage, setDims, onDim, land }

  return <Looks value={looks}><div className={p.kind === 'drawer' ? 'app shelves' : p.kind === 'foam' ? 'app foamy' : 'app'}>
    <header>
      <span className="logo" role="img" aria-label="ToolCrib Organizer"><svg height="15" viewBox="-4 -5 590 103" dangerouslySetInnerHTML={{ __html: lettering }} /><span>ORGANIZER</span></span>
      <nav aria-label="What to design">{kinds.map(([k, n]) => <button type="button" key={k} title={n} aria-label={n} aria-current={(p.editing ? 'drawer' : p.kind) === k ? 'page' : undefined} onClick={() => { land.current = p.editing; set({ ...p, kind: k, editing: null }); setMessage('') }}><Icon n={k} s={17} /><span>{n}</span></button>)}</nav>
      <div className="acts">
        <button type="button" className="ib" aria-label="Undo" title="Undo (Ctrl+Z)" disabled={!h.past.length} onClick={() => act({ do: 'undo' })}><Icon n="undo" /></button>
        <button type="button" className="ib" aria-label="Redo" title="Redo (Ctrl+Y)" disabled={!h.next.length} onClick={() => act({ do: 'redo' })}><Icon n="redo" /></button>
        <label className="ib" title="Open a saved project"><input className="vh" type="file" aria-label="Open a saved project" accept=".json,application/json" onChange={e => { void load(e.target.files?.[0]); e.target.value = '' }} /><Icon n="open" /></label>
        <button type="button" className="ib" aria-label="Save project file" title="Save project file (Ctrl+S)" onClick={() => void keep(p)}><Icon n="save" /></button>
        <button type="button" className="ib" aria-label={dark ? 'Use light theme' : 'Use dark theme'} title={dark ? 'Light theme' : 'Dark theme'} onClick={() => setDark(!dark)}><Icon n="theme" /></button>
        <div className="seg" role="group" aria-label="Units">{(['mm', 'in'] as const).map(u => <button type="button" key={u} aria-pressed={p.unit === u} onClick={() => set({ ...p, unit: u })}>{u}</button>)}</div>
        <button type="button" className="btn p" aria-haspopup="dialog" aria-expanded={menu} onClick={() => setMenu(!menu)}><Icon n="export" s={16} />Export</button>
      </div>
    </header>

    <main className="view" aria-label="3D view"><div ref={host} className="gl" />{tags.map((t, i) => <Callout key={i} el={t} k={i} dim={dims[i]} unit={p.unit} read={read} show={show} set={mm => onDim.current(i, mm)} />)}</main>
    {p.kind === 'drawer' ? <><DrawerMode key={p.at} {...mode} /><Drawers core={core} p={p} set={q => { set(q); setMessage('') }} /></> : p.kind === 'foam' ? <FoamMode {...mode} flat={flat} setFlat={setFlat} dark={dark} /> : p.kind === 'box' ? <BoxMode {...mode} /> : <DesignMode {...mode} sets={sets} />}

    {!(p.kind === 'foam' && flat) && <div className="pill" role="toolbar" aria-label="View">
      <button type="button" className="ib" aria-label="Fit to view" title="Fit to view (F)" onClick={() => view?.look('keep')}><Icon n="fit" /></button>
      <button type="button" className="ib txt" title="3D view (1)" onClick={() => view?.look('iso')}>3D</button>
      <button type="button" className="ib txt" title="Top view (2)" onClick={() => view?.look('top')}>Top</button>
      <button type="button" className="ib txt" title="Front view (3)" onClick={() => view?.look('front')}>Front</button>
      <button type="button" className="ib txt" title="Bottom view, to see the feet (4)" onClick={() => view?.look('bottom')}>Bottom</button>
      {([['tools', 'Show tools', 'tools'], ['section', 'Cut in half', 'section'], ['edges', 'Edges', 'edges'], ['sizes', 'Sizes', 'measure']] as const).map(([k, n, i]) =>
        (k !== 'tools' || p.kind !== 'bin' && p.kind !== 'foam' && p.kind !== 'box') && <button type="button" key={k} className="ib" aria-pressed={opts[k]} aria-label={n} title={n} onClick={() => setOpts({ ...opts, [k]: !opts[k] })}><Icon n={i} /></button>)}
    </div>}

  </div></Looks>
}
