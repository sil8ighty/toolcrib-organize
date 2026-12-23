import { useEffect, useMemo, useRef, useState } from 'react'
import type { Exact } from './engine/exact.worker.ts'
import { stl, threemf, together } from './engine/files.ts'
import { prepare, slug, tooBig } from './engine/pack.ts'
import type { Bin, Design, Output, Rack, Rect, Shown, ToolSet } from './engine/types.ts'
import { exacter, mesher } from './engine/workers.ts'
import { Icon } from './fields.tsx'
import { BinInside, BinOutside, RackOutside } from './panels.tsx'
import { download, Line, Sheet, type Job, type Mode } from './shared.tsx'
import { SizeTable } from './SizeTable.tsx'
import { add, bare, called, count, cutters, design, fmt, lifted, made, newShelf, openShelf, plainRim, settle, shelves, taller, type Built, type DesignKind } from './state.ts'
import { ALONE, type Ghost, type Sides } from './viewport.ts'

type Clash = { row: number; volume: number }

/** One bin or tool organizer, on its own or being changed inside a drawer. */
export function DesignMode({ core, p, set, view, read, show, menu, setMenu, message, setMessage, setDims, onDim, land, sets }: Mode & { sets: ToolSet[] }) {
  const kind = p.kind as DesignKind, d = design(p), editing = p.items.find(i => i.id === p.editing)
  const [focus, setFocus] = useState<number | null>(null)
  const [preview, setPreview] = useState<{ out: Output; shown: Shown[]; clash: Clash[] } | null>(null)
  const [exact, setExact] = useState<{ out: Output; shown: Exact[]; ms: number } | { out: Output; error: string } | null>(null)
  const [error, setError] = useState(''), [job, setJob] = useState<Job>(null)

  const change = (next: Design, tag = '') => {
    if (editing) set(settle(core, { ...p, items: p.items.map(i => i.id === editing.id ? { ...i, design: next } : i) }, editing.id), tag)
    else set({ ...p, [kind]: bare(next) }, tag)
  }
  const built = useMemo<Built>(() => { try { return { out: core.build(d), error: null } } catch (e) { return { out: null, error: (e as Error).message } } }, [core, kind, editing?.design, p[kind]]) // eslint-disable-line
  const out = built.out

  // Live preview: always works on the newest design and skips the ones between.
  const want = useRef<Output | null>(null), busy = useRef(false)
  useEffect(() => {
    want.current = out
    const run = async () => {
      if (busy.current) return
      busy.current = true
      while (want.current) {
        const o = want.current; want.current = null
        try {
          const r = await mesher.call<{ shown: Shown[]; clash: Clash[] }>('build', { parts: o.parts, refs: o.refs }, 20_000)
          setPreview({ out: o, ...r }); setError('')
        } catch (e) { setError((e as Error).message) }
      }
      busy.current = false
    }
    void run()
  }, [out])

  // Exact solids follow once the design settles, again newest only.
  const next = useRef<Output | null>(null), solving = useRef(false)
  useEffect(() => {
    if (!preview || preview.out !== out || job) return
    const wait = setTimeout(async () => {
      next.current = preview.out
      if (solving.current) return
      solving.current = true
      while (next.current) {
        const o = next.current; next.current = null
        try { setExact({ out: o, ...await exacter.call<{ shown: Exact[]; ms: number }>('build', { parts: o.parts }) }) }
        catch (e) { setExact({ out: o, error: (e as Error).message }) }
      }
      solving.current = false
    }, 350)
    return () => { clearTimeout(wait); next.current = null }
  }, [preview, out, !!job]) // eslint-disable-line

  useEffect(() => { setFocus(null); setJob(null) }, [kind, p.editing])
  useEffect(() => { if (menu) setJob(null) }, [menu])

  const solids = exact && 'shown' in exact && exact.out === preview?.out ? exact.shown : null, drawn = useRef('')
  const empty = d.kind !== 'bin' && !d.sizes.length
  useEffect(() => {
    if (view && empty) { view.show([], [1, 1, 1]); drawn.current = ''; return }
    if (!view || !preview) return
    view.show(solids ? [...solids, ...preview.shown.filter(s => s.role === 'tool')] : preview.shown, preview.out.size)
    const at = kind + (p.editing ?? '')
    if (drawn.current !== at) { drawn.current = at; view.look('iso') }
    frame()
  }, [view, preview, solids, empty]) // eslint-disable-line
  useEffect(() => { view?.select(focus) }, [view, focus, preview, solids])

  const size = out?.size ?? (empty ? null : preview?.out.size) ?? [0, 0, 0], dims = size.map(show)
  // Bins can be pulled to size, or have a size typed over, right in the view.
  const box: Rect = [-size[0] / 2, -size[1] / 2, size[0] / 2, size[1] / 2]
  const frame = () => view?.grips(kind === 'bin' && out ? box : null, size[2], true)
  useEffect(() => { frame(); return () => view?.grips(null) }, [view, kind, size.join(), !!out]) // eslint-disable-line
  useEffect(() => { setDims(empty ? [] : size.map(mm => ({ mm, edit: kind === 'bin' }))) }, [size.join(), kind]) // eslint-disable-line
  const bite = p.unit === 'in' ? 25.4 / 16 : 1
  /** The same bin with one side near this size, in cells when it has feet. */
  const resized = (b: { kind: 'bin' } & Bin, k: 0 | 1, mm: number, typed = false): { kind: 'bin' } & Bin => {
    if (b.base.kind === 'flat') { const v = Math.min(1000, Math.max(15, typed ? mm : Math.round(mm / bite) * bite)); return { ...b, [k ? 'depth' : 'width']: +v.toFixed(3) } }
    const now = k ? b.ny : b.nx, step = now % 1 || b.base.half ? 0.5 : 1, n = (mm - b.base.over[k] - b.base.over[k + 2] + b.base.clearance) / b.base.pitch
    return { ...b, [k ? 'ny' : 'nx']: Math.min(20, Math.max(step, Math.round(n / step) * step)) }
  }
  const pulled = (next: { kind: 'bin' } & Bin, sides: Sides, done: boolean): Ghost[] => {
    const o = made(core, next)
    if (done) { if (typeof o === 'string') setMessage(o); else { setMessage(''); if (JSON.stringify(next) !== JSON.stringify(d)) change(next) } frame(); return [] }
    const s = typeof o === 'string' ? size : o.size, r = [...box] as Rect
    for (const k of [0, 1]) if (sides[k]) r[k] = r[k + 2] - s[k]; else r[k + 2] = r[k] + s[k]
    return [{ id: ALONE, rect: r, z: 0, h: s[2], ok: typeof o !== 'string', text: (sides.some(Boolean) ? [s[0], s[1]] : [s[2]]).map(show).join(' × ') }]
  }
  useEffect(() => {
    onDim.current = (which, mm) => {
      if (d.kind !== 'bin') return
      const next = which === 2 ? taller(core, d, mm) : resized(d, which as 0 | 1, mm, true), o = made(core, next)
      if (typeof o === 'string') return setMessage(o)
      change(next)
      setMessage(Math.abs(o.size[which] - mm) > 0.05 ? `Bins with Gridfinity feet come in ${fmt(d.base.pitch, p.unit)} ${p.unit} steps, so this is the nearest. A flat base can be any size.` : '')
    }
    if (!view) return
    view.onPick = r => setFocus(r); view.onDrag = () => null; view.onDrop = () => {}; view.onDraw = () => []
    view.onStretch = (sides, dx, dy, done) => {
      if (d.kind !== 'bin') return []
      let next = d
      if (sides[0] || sides[2]) next = resized(next, 0, size[0] + (sides[0] ? -dx : dx))
      if (sides[1] || sides[3]) next = resized(next, 1, size[1] + (sides[1] ? -dy : dy))
      return pulled(next, sides, done)
    }
    view.onLift = (dz, done) => d.kind === 'bin' ? pulled(lifted(core, d, dz, bite), [false, false, false, false], done) : []
  })
  const flat = kind === 'bin' && (d as unknown as Bin).lid === 'flat'
  const big = useMemo(() => preview ? tooBig(preview.shown, p.printer, flat, v => `${show(v)} ${p.unit}`) : [], [preview, p.printer, p.unit, flat]) // eslint-disable-line

  const exportAs = async (k: '3mf' | 'step' | 'stl') => {
    if (!out || !preview || preview.out !== out) return
    setJob({ busy: 'Building and checking' })
    const name = `toolcrib-${kind}-${size.map(v => Math.round(v)).join('x')}`, up = k.toUpperCase()
    try {
      // One solid piece for STL, which can't hold colors.
      const r = await prepare(k === 'stl' && out.rim !== null ? core.build(plainRim(d)).parts : out.parts, flat)
      if (r.ok) {
        if (k === 'step') download(name + '.step', r.step, 'model/step')
        if (k === '3mf') download(name + '.3mf', threemf(r.items) as BlobPart, 'model/3mf')
        const items = d.label_style === 'top' ? together(r.items) : r.items
        if (k === 'stl') for (const i of items) download(items.length > 1 ? `${name}-${slug(i.name)}.stl` : name + '.stl', stl(i.mesh) as BlobPart, 'model/stl')
      }
      setJob({ checks: r.checks, ok: r.ok, name: up })
    } catch (e) { setJob({ checks: [{ ok: false, text: (e as Error).message }], ok: false, name: up }) }
  }

  // Putting it in a drawer: the open one, another, or a new one.
  const drawers = shelves(p), [target, setTarget] = useState(p.at), [full, setFull] = useState(false)
  const to = drawers.find(s => s.id === target)
  const send = (id: string) => {
    const s = drawers.find(s => s.id === id), r = add(core, s ? openShelf(p, id) : newShelf(p), d)
    if (r) { land.current = r.id; setFull(false); setMessage(''); set({ ...r.p, kind: 'drawer', editing: null }) }
    else { setFull(!!s); setMessage(s ? `There is no open space for this in ${s.name}.` : 'This is bigger than the drawer. Make it smaller, or make a drawer bigger first.') }
  }
  useEffect(() => { setFull(false) }, [p[kind], target]) // eslint-disable-line
  const fresh = preview?.out === out, tools = out?.refs.length ?? 0
  const flagged = new Set([...(out?.notes.filter(n => n.level === 'warn').flatMap(n => n.rows ?? []) ?? []), ...(fresh ? preview?.clash.map(c => c.row) ?? [] : [])])
  const rack = d.kind === 'bin' ? null : d, bin = d.kind === 'bin' ? d : null
  const rows = out?.rows ?? (rack && preview?.out.rows.length === rack.sizes.length ? preview.out.rows : [])
  const L = { unit: p.unit, read }
  const setRack = (r: Rack, t?: string) => rack && change({ kind: rack.kind, ...r } as Design, t), setBin = (b: Bin, t?: string) => change({ ...b, kind: 'bin' } as Design, t)

  return <>
    {built.error && <p className="stop" role={empty ? undefined : 'alert'}><Icon n={empty ? 'info' : 'warn'} />{built.error}</p>}
    {!preview && !built.error && <p className="stop">{error || 'Loading the geometry engine'}</p>}
    {!built.error && preview && <div className="bar">{editing
      ? <><span>In {drawers.find(s => s.id === p.at)?.name}: <b>{editing.name || called(editing.design, p.unit)}</b></span><button type="button" className="btn p" onClick={() => { land.current = editing.id; set({ ...p, kind: 'drawer', editing: null }) }}>Back to drawer</button></>
      : <><button type="button" className="btn p" onClick={() => send(to ? target : '')}><Icon n="drawer" s={16} />Add to {to?.name ?? 'a new drawer'}</button>
        <select aria-label="Which drawer to add it to" value={to ? target : ''} onChange={e => setTarget(e.target.value)}>{drawers.map(s => <option key={s.id} value={s.id}>{s.name}</option>)}<option value="">New drawer</option></select></>}</div>}

    <aside className="card left" aria-label={rack ? 'Tools' : 'Inside the bin'}>
      <h2>{rack ? rack.kind === 'collet' && rack.series ? `${rack.series} collets` : { socket: 'Sockets', wrench: 'Wrenches', collet: 'Collets', cutter: cutters[rack.cutter] }[rack.kind] : 'Inside the bin'}{rack && <span className="num">{count(rack)}</span>}</h2>
      <div className="scroll">{rack
        ? <SizeTable key={kind + p.editing} kind={rack.kind} rack={rack} rows={rows} flagged={flagged} unit={p.unit} sets={sets} read={read} focus={focus} setFocus={setFocus}
            expand={(t, s) => core.sizes(t, s)} nominal={(s, u) => core.nominal(s, u)} set={setRack} />
        : bin && <BinInside value={bin} set={setBin} {...L} />}</div>
    </aside>

    <aside className="card right" aria-label="Settings">
      <h2>{rack ? 'Organizer' : 'Outside the bin'}</h2>
      <div className="scroll">{rack ? <RackOutside key={kind + p.editing} kind={rack.kind} value={rack} set={setRack} {...L} /> : bin && <BinOutside value={bin} set={setBin} {...L} />}</div>
      <section className="checks" aria-label="Checks" aria-live="polite">
        {message && <Line n="warn" t={message} />}
        {full && !editing && <button type="button" className="btn" onClick={() => send('')}>Put it in a new drawer</button>}
        {error && <Line n="warn" t={error} />}
        {out && fresh && !!tools && (preview.clash.length
          ? <Line n="warn" t={`These don’t fit their place: ${[...new Set(preview.clash.map(c => rows[c.row]?.size))].join(', ')}`} />
          : <Line n="ok" t={`All ${tools} tools fit without touching`} />)}
        {out && fresh && (big.length ? big.map(t => <Line key={t} n="warn" t={t} />) : <Line n="ok" t="Fits your printer" />)}
        {out?.notes.map(n => <Line key={n.text} n={n.level} t={n.text} />)}
      </section>
    </aside>

    <footer>
      <span>Outside <b className="num">{dims.join(' × ')} {p.unit}</b></span>
      <span>Plastic if solid <b className="num">{preview && !empty ? Math.round(preview.shown.filter(s => s.role !== 'tool').reduce((v, s) => v + s.volume * s.count, 0) / 1000) : 0} cm³</b></span>
      <span className="end" title={solids && exact && 'ms' in exact ? `Exact solids took ${Math.round(exact.ms)} ms` : ''}>{exact && 'error' in exact && exact.out === out ? 'The CAD engine couldn’t build this design' : solids && fresh ? 'Exact CAD solid' : 'Preview'}</span>
    </footer>

    {menu && <Sheet options={[['3mf', '3MF', 'For 3D printing, with colors'], ['step', 'STEP', 'Solid model for CAD'], ['stl', 'STL', 'For any slicer']]} ready={!!out && fresh && !error} run={k => void exportAs(k)} job={job}
      close={() => setMenu(false)} printer={p.printer} setPrinter={(printer, t) => set({ ...p, printer }, t)} {...L} />}
  </>
}
