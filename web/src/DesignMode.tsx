import { useContext, useEffect, useMemo, useRef, useState } from 'react'
import { useBuild } from './build.ts'
import { ColorFields, SpoolList } from './Colors.tsx'
import { painter, plain, shade, spools } from './colors.ts'
import { stl, threemf } from './engine/files.ts'
import { prepare, slicerOf, slug, tooBig, type DrawerKind } from './engine/pack.ts'
import type { Bin, Design, Output, Rack, Rect, ToolSet } from './engine/types.ts'
import { Icon } from './fields.tsx'
import { begin, Looks, startOf, StartPick, type Start } from './looks.tsx'
import { BinInside, BinOutside, RackOutside } from './panels.tsx'
import { download, Line, Name, Sheet, type Job, type Mode } from './shared.tsx'
import { SizeTable } from './SizeTable.tsx'
import { ThingTable } from './ThingTable.tsx'
import { add, alter, bare, blocks, byName, called, count, cutters, design, fillUp, fmt, hangs, lifted, made, newShelf, openShelf, printing, railed, shelves, splits, stretched, taller, type Built, type DesignKind } from './state.ts'
import { ALONE, type Ghost, type Sides } from './viewport.ts'

/** One bin or tool organizer, on its own or being changed inside a drawer. */
export function DesignMode({ core, p, set, view, read, show, menu, setMenu, message, setMessage, setDims, onDim, land, sets }: Mode & { sets: ToolSet[] }) {
  const kind = p.kind as DesignKind, d = design(p), editing = p.items.find(i => i.id === p.editing)
  const [focus, setFocus] = useState<number | null>(null)
  const [job, setJob] = useState<Job>(null)

  /** Returns what stood in the way, if anything did. */
  const change = (next: Design, tag = '', low?: [boolean, boolean]): string => {
    if (!editing) { set({ ...p, [kind]: bare(next) }, tag); return '' }
    const r = alter(core, p, editing.id, next, low)
    setMessage(r.why); if (r.p !== p) set(r.p, tag && editing.id + tag)
    return r.why
  }
  const built = useMemo<Built>(() => { const o = made(core, d); return typeof o === 'string' ? { out: null, error: o } : { out: o, error: null } }, [core, kind, editing?.design, p[kind]]) // eslint-disable-line
  const out = built.out

  const { preview, exact, error, solids } = useBuild(out, !!job), known = out ?? preview?.out, zones = known?.zones ?? [], filled = known ? spools(known.parts.map(q => ({ zone: q.zone, color: shade(d, q.zone) }))) : []

  useEffect(() => { setFocus(null); setJob(null) }, [kind, p.editing])
  useEffect(() => { if (menu) setJob(null) }, [menu])

  const drawn = useRef(''), hues = JSON.stringify([d.colors, d.rim_on && d.rim_color])
  const empty = d.kind !== 'bin' && !d.sizes.length
  useEffect(() => {
    if (view && empty) { view.show([], [1, 1, 1]); drawn.current = ''; return }
    // Nothing of this kind was ever drawn, so don't leave the last kind up.
    if (view && !out && !preview) { view.show([], [1, 1, 1]); drawn.current = ''; return }
    if (!view || !preview) return
    view.show(solids ? [...solids, ...preview.shown.filter(s => s.role === 'tool')] : preview.shown, preview.out.size, false, [], painter(d))
    const at = kind + (p.editing ?? '')
    if (drawn.current !== at) { drawn.current = at; view.look('iso') }
    frame()
  }, [view, preview, solids, empty, hues]) // eslint-disable-line
  useEffect(() => { view?.select(focus) }, [view, focus, preview, solids, hues])

  const size = out?.size ?? (empty ? null : preview?.out.size) ?? [0, 0, 0], dims = size.map(show)
  // Anything can be pulled to size, or have a size typed over, right in the view.
  const box: Rect = [-size[0] / 2, -size[1] / 2, size[0] / 2, size[1] / 2]
  const frame = () => view?.grips(out ? box : null, size[2], kind === 'bin')
  useEffect(() => { frame(); return () => view?.grips(null) }, [view, kind, size.join(), !!out]) // eslint-disable-line
  useEffect(() => { setDims(empty ? [] : size.map((mm, k) => ({ mm, edit: kind === 'bin' || k < 2 }))) }, [size.join(), kind]) // eslint-disable-line
  const bite = p.unit === 'in' ? 25.4 / 16 : 1
  /** The same bin with one side near this size, in cells when it has feet. */
  const resized = (b: { kind: 'bin' } & Bin, k: 0 | 1, mm: number, typed = false): { kind: 'bin' } & Bin => {
    if (b.base.kind === 'flat') { const v = Math.min(1000, Math.max(15, typed ? mm : Math.round(mm / bite) * bite)); return { ...b, [k ? 'depth' : 'width']: +v.toFixed(3) } }
    const now = k ? b.ny : b.nx, step = now % 1 || b.base.half ? 0.5 : 1, n = (mm - b.base.over[k] - b.base.over[k + 2] + b.base.clearance) / b.base.pitch
    return { ...b, [k ? 'ny' : 'nx']: Math.min(20, Math.max(step, Math.round(n / step) * step)) }
  }
  const pulled = (next: Design, sides: Sides, done: boolean): Ghost[] => {
    const low: [boolean, boolean] = [sides[0], sides[1]]
    if (done) { const o = made(core, next); if (typeof o === 'string') setMessage(o); else { setMessage(''); if (JSON.stringify(next) !== JSON.stringify(d)) change(next, '', low) } frame(); return [] }
    // In a drawer it only goes as far as there is room.
    const o = made(core, editing ? alter(core, p, editing.id, next, low).p.items.find(i => i.id === editing.id)!.design : next)
    const s = typeof o === 'string' ? size : o.size, r = [...box] as Rect
    for (const k of [0, 1]) if (sides[k]) r[k] = r[k + 2] - s[k]; else r[k + 2] = r[k] + s[k]
    return [{ id: ALONE, rect: r, z: 0, h: s[2], ok: typeof o !== 'string', text: (sides.some(Boolean) ? [s[0], s[1]] : [s[2]]).map(show).join(' × ') }]
  }
  useEffect(() => {
    onDim.current = (which, mm) => {
      if (d.kind !== 'bin') {
        if (which === 2) return
        const next = stretched(core, d, which as 0 | 1, mm), o = made(core, next), why = change(next)
        return setMessage(why || (typeof o === 'string' ? o : Math.abs(o.size[which] - mm) > 0.5 ? d.base.kind === 'grid' ? `Holders with Gridfinity feet come in ${fmt(d.base.pitch * (d.base.half ? 0.5 : 1), p.unit)} ${p.unit} steps, so this is the nearest that fits.` : `These tools need at least ${show(o.size[which])} ${p.unit}.` : ''))
      }
      const next = which === 2 ? taller(core, d, mm) : resized(d, which as 0 | 1, mm, true), o = made(core, next)
      if (typeof o === 'string') return setMessage(o)
      const why = change(next)
      setMessage(why ? why : Math.abs(o.size[which] - mm) > 0.05 ? `Bins with Gridfinity feet come in ${fmt(d.base.pitch, p.unit)} ${p.unit} steps, so this is the nearest. A flat base can be any size.` : '')
    }
    if (!view) return
    view.onPick = r => setFocus(r); view.onDrag = () => null; view.onDrop = () => {}; view.onDraw = () => []
    view.onStretch = (sides, dx, dy, done) => {
      if (d.kind !== 'bin') {
        let next = d
        if (sides[0] || sides[2]) next = stretched(core, next, 0, size[0] + (sides[0] ? -dx : dx), bite)
        if (sides[1] || sides[3]) next = stretched(core, next, 1, size[1] + (sides[1] ? -dy : dy), bite)
        return pulled(next, sides, done)
      }
      let next = d
      if (sides[0] || sides[2]) next = resized(next, 0, size[0] + (sides[0] ? -dx : dx))
      if (sides[1] || sides[3]) next = resized(next, 1, size[1] + (sides[1] ? -dy : dy))
      return pulled(next, sides, done)
    }
    view.onLift = (dz, done) => d.kind === 'bin' ? pulled(lifted(core, d, dz, bite), [false, false, false, false], done) : []
  })
  const flat = kind === 'bin' && (d as unknown as Bin).lid === 'flat'
  // Long tools fit any printer when they lie across blocks.
  const inBlocks = useMemo(() => { const next = d.kind === 'hand' && d.hold !== 'blocks' ? { ...d, hold: 'blocks' as const } : null; return next && typeof made(core, next) !== 'string' ? next : null }, [core, d]) // eslint-disable-line
  const big = useMemo(() => preview ? tooBig(preview.shown, p.printer, flat, v => `${show(v)} ${p.unit}`) : [], [preview, p.printer, p.unit, flat]) // eslint-disable-line

  const exportAs = async (k: DrawerKind) => {
    if (!out || !preview || preview.out !== out) return
    setJob({ busy: 'Building and checking' })
    const name = `toolcrib-${kind}-${size.map(v => Math.round(v)).join('x')}`, up = k === 'prusa' ? '3MF' : k.toUpperCase()
    try {
      // One solid piece for STL, which can't hold colors.
      const r = await prepare(k === 'stl' ? (made(core, plain(d)) as Output).parts : out.parts, flat)
      if (r.ok) {
        if (k === 'step') download(name + '.step', r.step, 'model/step')
        if (k === '3mf' || k === 'prusa') download(name + (k === 'prusa' ? '-prusaslicer.3mf' : '.3mf'), threemf(r.items.map(i => ({ ...i, color: shade(d, i.zone ?? 'body') })), slicerOf(k), filled.map(s => s.hex)) as BlobPart, 'model/3mf')
        if (k === 'stl') for (const i of r.items) download(r.items.length > 1 ? `${name}-${slug(i.name)}.stl` : name + '.stl', stl(i.mesh) as BlobPart, 'model/stl')
      }
      setJob({ checks: r.checks, ok: r.ok, name: up })
    } catch (e) { setJob({ checks: [{ ok: false, text: (e as Error).message }], ok: false, name: up }) }
  }

  // Back to the drawer, or on to the next organizer in it.
  const done = () => { if (editing) { land.current = editing.id; setMessage(''); set({ ...p, kind: 'drawer', editing: null }) } }
  const step = (by: number) => { const l = p.items, i = l[(l.findIndex(i => i.id === p.editing) + by + l.length) % l.length]; setMessage(''); set({ ...p, kind: i.design.kind, editing: i.id }) }
  useEffect(() => {
    const key = (e: KeyboardEvent) => { if (e.key === 'Escape' && !menu && !/^(INPUT|SELECT|TEXTAREA)$/.test((e.target as HTMLElement).tagName)) done() }
    addEventListener('keydown', key); return () => removeEventListener('keydown', key)
  })
  const troubles = useMemo(() => { try { return editing ? core.plan(p.drawer, blocks(core, p)).troubles.filter(t => t.id === editing.id) : [] } catch { return [] } }, [core, p.drawer, p.items, p.editing, p.unit]) // eslint-disable-line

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

  const named = { ...(kind === 'slant' ? { rim: 'Tips' } : {}), ...(rack ? { text: 'Labels' } : {}) }

  // Going back to a kind brings back the bin it was.
  const kept = useRef(new Map<string, Bin>())
  const turnInto = (k: Start) => {
    if (!bin || startOf(bin) === k) return
    const at = p.editing ?? ''
    kept.current.set(at + startOf(bin), bin)
    setBin((!editing && kept.current.get(at + k)) || begin(bin, k, !!editing))
  }

  // Tools too long to lie on a wall can hang from a rail instead.
  const looks = useContext(Looks)
  const toRail = () => rack && set({ ...p, kind: 'rail', editing: null, rail: railed(p.rail, rack, rows, { rails: looks.rails, hand: Object.fromEntries(looks.forms.map(f => [f.id, f.group])) }) })

  return <>
    {built.error && <p className="stop" role={empty ? undefined : 'alert'}><Icon n={empty ? 'info' : 'warn'} />{built.error}</p>}
    {!preview && !built.error && <p className="stop">{error || 'Loading the geometry engine'}</p>}
    {(editing || !built.error && preview) && <div className="bar">{editing
      ? <><button type="button" className="btn turn" aria-label="Previous in this drawer" title="Previous in this drawer" disabled={p.items.length < 2} onClick={() => step(-1)}><Icon n="chev" s={14} /></button>
        <span>In {drawers.find(s => s.id === p.at)?.name}: <b>{editing.name || called(editing.design, p.unit)}</b></span>
        <button type="button" className="btn" aria-label="Next in this drawer" title="Next in this drawer" disabled={p.items.length < 2} onClick={() => step(1)}><Icon n="chev" s={14} /></button>
        <button type="button" className="btn p" title="Back to the drawer (Esc)" onClick={done}>Done</button></>
      : kind === 'rail' ? <span>A tool rail hangs on a wall, so it doesn’t go in a drawer</span>
      : <>{'hang' in d && d.hang !== 'none' && (!rack || hangs(rack.kind)) && <span className="mut">Without its back:</span>}<button type="button" className="btn p" onClick={() => send(to ? target : '')}><Icon n="drawer" s={16} />Add to {to?.name ?? 'a new drawer'}</button>
        <select aria-label="Which drawer to add it to" value={to ? target : ''} onChange={e => setTarget(e.target.value)}>{drawers.map(s => <option key={s.id} value={s.id}>{s.name}</option>)}<option value="">New drawer</option></select></>}</div>}

    <aside className="card left" aria-label={rack ? 'Tools' : 'Inside the bin'}>
      <h2>{rack ? rack.kind === 'collet' && rack.series ? `${rack.series} collets` : { socket: 'Sockets', wrench: 'Wrenches', collet: 'Collets', cutter: cutters[rack.cutter], hand: 'Hand tools', slant: 'Slanted rack', rail: 'Tool rail', steps: 'Stepped stand' }[rack.kind] : 'Bin'}{rack && <span className="num">{count(rack)}</span>}</h2>
      <div className="scroll">{rack && byName(rack.kind)
        ? <ThingTable key={kind + p.editing} kind={rack.kind} rack={rack} rows={rows} flagged={flagged} read={read} unit={p.unit} focus={focus} setFocus={setFocus} set={setRack} />
        : rack ? <SizeTable key={kind + p.editing} kind={rack.kind} rack={rack} rows={rows} flagged={flagged} unit={p.unit} sets={sets} read={read} focus={focus} setFocus={setFocus}
            expand={(t, s) => core.sizes(t, s)} nominal={(s, u) => core.nominal(s, u)} set={setRack} fill={(next, i) => fillUp(core, rack, { ...next, kind: rack.kind }, i)} />
        : bin && <><StartPick sized={!!editing} value={startOf(bin)} set={turnInto} /><BinInside value={bin} set={setBin} {...L} /></>}</div>
    </aside>

    <aside className="card right" aria-label="Settings">
      <h2>{rack ? 'Organizer' : 'Outside the bin'}</h2>
      <div className="scroll">{editing && <div className="sec"><Name p={p} i={editing} set={set} />{bin && <p className="mut sm">Changes here affect only this bin.</p>}</div>}{zones.length > 0 && <ColorFields key={'hues' + kind + p.editing} value={d as Bin} zones={zones} usual={d.base.kind === 'grid' ? 4.75 : 3} spools={filled} {...L} called={named}
        set={(v, t) => change((kind === 'slant' && v.rim_on && !d.rim_on ? { ...v, rim_h: Math.max(v.rim_h, 8) } : v) as unknown as Design, t)} />}{rack ? <RackOutside key={kind + p.editing} printer={p.printer} placed={!!editing} onRail={rack.sizes.length > 0 && rows.length === rack.sizes.length ? toRail : undefined} kind={rack.kind} value={rack} set={setRack} {...L} /> : bin && <BinOutside whole={!!editing} value={bin} set={setBin} {...L} />}</div>
      <section className="checks" aria-label="Checks" aria-live="polite">
        {message && <Line n="warn" t={message} />}
        {full && !editing && <button type="button" className="btn" onClick={() => send('')}>Put it in a new drawer</button>}
        {error && <Line n="warn" t={error} />}
        {troubles.map(t => <Line key={t.text} n="warn" t={t.text} />)}
        {out && fresh && !!tools && (preview.clash.length
          ? <Line n="warn" t={`These don’t fit their place: ${[...new Set(preview.clash.map(c => rows[c.row]?.size))].join(', ')}`} />
          : <Line n="ok" t={`All ${tools} tools fit without touching`} />)}
        {out && fresh && (big.length ? big.map(t => <Line key={t} n="warn" t={t} />) : <Line n="ok" t="Fits your printer" />)}
        {fresh && big.length > 0 && rack && out && out.size[1] > Math.max(p.printer[0], p.printer[1]) && inBlocks && <button type="button" className="btn p" onClick={() => setRack(inBlocks)}>Use linked blocks instead</button>}
        {fresh && big.length > 0 && rack && out && out.size[1] <= Math.max(p.printer[0], p.printer[1]) && splits(rack.kind, rack) && !(rack.split && rack.bed[0] === p.printer[0] && rack.bed[1] === p.printer[1]) && <button type="button" className="btn p" onClick={() => setRack({ ...rack, split: true, bed: [p.printer[0], p.printer[1]] })}>Split it to fit your printer</button>}
        {out?.notes.map(n => <Line key={n.text} n={n.level} t={n.text} />)}
      </section>
    </aside>

    <footer>
      <span>Outside <b className="num">{dims.join(' × ')} {p.unit}</b></span>
      <span>Plastic if solid <b className="num">{preview && !empty ? Math.round(preview.shown.filter(s => s.role !== 'tool').reduce((v, s) => v + s.volume * s.count, 0) / 1000) : 0} cm³</b></span>
      <span className="end" title={solids && exact && 'ms' in exact ? `Exact solids took ${Math.round(exact.ms)} ms` : ''}>{exact && 'error' in exact && exact.out === out ? 'The CAD engine couldn’t build this design' : solids && fresh ? 'Exact CAD solid' : 'Preview'}</span>
    </footer>

    {menu && <Sheet options={[['3mf', '3MF', 'Bambu Studio and OrcaSlicer, with colors'], ['prusa', '3MF', 'PrusaSlicer, with colors'], ['step', 'STEP', 'Solid model for CAD'], ['stl', 'STL', 'For any slicer, in one color']]} ready={!!out && fresh && !error} run={k => void exportAs(k)} job={job}
      close={() => setMenu(false)} printer={p.printer} setPrinter={(printer, t) => set(printing(p, printer), t)} {...L}><SpoolList spools={filled} called={named} /></Sheet>}
  </>
}
