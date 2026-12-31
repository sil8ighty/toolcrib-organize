import { FontPick } from '../looks.tsx'
import { useEffect, useMemo, useRef, useState, type PointerEvent as Press } from 'react'
import { strToU8, zipSync } from 'fflate'
import { stl, threemf, type Check as Tested } from '../engine/files.ts'
import { prepare, slug } from '../engine/pack.ts'
import type { Board, Foam, FoamItem, FoamTool, P2, Shown } from '../engine/types.ts'
import { mesher } from '../engine/workers.ts'
import { Check, Color, Count, Entry, Icon, Length, Pick, Section } from '../fields.tsx'
import { Line, Sheet, download, type Job, type Mode } from '../shared.tsx'
import { shelves } from '../state.ts'
import { BoardView, Thumb } from './BoardView.tsx'
import { boxOf, change, copy, depthFor, drop, floorOf, itemOf, lineUp, measure, newId, relabel, remove, retool, shape, shift, turned } from './edit.ts'
import { shapeOf, without } from './outline.ts'
import { PhotoRoom, type Drop } from './PhotoRoom.tsx'
import type { StageRef } from './Stage.tsx'

type Kind = 'dxf' | 'svg' | 'pdf' | 'step' | 'stl' | '3mf'
/** Foam as it is sold, long side first. */
const stock: [string, number, number][] = [['24 × 48 in sheet', 1219.2, 609.6], ['24 × 24 in', 609.6, 609.6], ['12 × 24 in', 609.6, 304.8], ['600 × 400 mm', 600, 400], ['300 × 200 mm', 300, 200]]
const fold = (s: string) => /^#[0-9a-f]{6}$/i.test(s) ? parseInt(s.slice(1, 3), 16) * 0.3 + parseInt(s.slice(3, 5), 16) * 0.6 + parseInt(s.slice(5, 7), 16) * 0.1 : 0

export function FoamMode(m: Mode & { flat: boolean; setFlat: (on: boolean) => void; dark: boolean }) {
  const { core, p, set, view, show, flat, setFlat } = m, L = { unit: p.unit, read: m.read }, foam = p.foam
  const [trial, setTrial] = useState<Foam | null>(null), now = trial ?? foam, [sel, setSel] = useState<string[]>([]), [edit, setEdit] = useState<string | null>(null), [node, setNode] = useState<number | null>(null)
  const [room, setRoom] = useState(false), [file, setFile] = useState<Drop | null>(null), [job, setJob] = useState<Job>(null), [tiles, setTiles] = useState(true)
  const stage = useRef<StageRef>(null), put = (f: Foam, tag = '') => { setTrial(null); set({ ...p, foam: f }, tag) }, s = (c: Partial<Foam>, tag = '') => put({ ...foam, ...c }, tag)
  const [board, error] = useMemo((): [Board | null, string] => { try { return [core.foam(now), ''] } catch (e) { return [null, (e as Error).message] } }, [core, now])
  const last = useRef<Board | null>(null); if (board) last.current = board
  const said = (t: string) => t.replace(/‹(-?[\d.]+)›/g, (_, v) => `${show(+v)} ${p.unit}`), notes = board?.notes ?? [], bad = useMemo(() => new Set(notes.filter(n => n.level === 'warn').flatMap(n => n.ids)), [board]) // eslint-disable-line
  // Undo can take away what was selected.
  const has = (id: string) => now.items.some(i => i.id === id) || now.labels.some(l => l.id === id), picked = sel.filter(has), item = picked.length === 1 ? now.items.find(i => i.id === picked[0]) : undefined, tool = item && now.tools.find(t => t.id === item.tool), label = picked.length === 1 ? now.labels.find(l => l.id === picked[0]) : undefined
  const opened = edit && has(edit) ? edit : null, pockets = picked.filter(id => now.items.some(i => i.id === id))
  const pick = (ids: string[]) => { setSel(ids); setEdit(null); setNode(null) }

  // Photos can be dropped or pasted anywhere on this page.
  const take = (f?: File | null) => { if (f && (/^image\//.test(f.type) || /\.hei[cf]$/i.test(f.name))) { m.setMenu(false); setRoom(true); setFile({ file: f, at: Date.now() }) } }
  useEffect(() => {
    const paste = (e: ClipboardEvent) => { const f = [...e.clipboardData?.files ?? []][0]; if (f) { e.preventDefault(); take(f) } }, over = (e: DragEvent) => { if (e.dataTransfer?.types.includes('Files')) e.preventDefault() }, let_ = (e: DragEvent) => { const f = e.dataTransfer?.files[0]; if (f) { e.preventDefault(); take(f) } }
    addEventListener('paste', paste); addEventListener('dragover', over); addEventListener('drop', let_)
    return () => { removeEventListener('paste', paste); removeEventListener('dragover', over); removeEventListener('drop', let_) }
  })

  const reshape = (id: string) => { const b = board && boxOf(board, id); setFlat(true); setEdit(id); setNode(null); if (b) requestAnimationFrame(() => stage.current?.fit([b[0] - 8, foam.d - b[3] - 8, b[2] + 8, foam.d - b[1] + 8])) }
  const nudge = p.unit === 'in' ? 25.4 / 16 : 1
  const copied = () => { const c = copy(foam, picked); put(c.foam); pick(c.ids) }, gone = () => { put(remove(foam, picked)); pick([]) }
  const dropNode = () => { const i = foam.items.find(i => i.id === opened), t = i && foam.tools.find(t => t.id === i.tool); if (t && node !== null) { put(retool(foam, t.id, { outline: without(shapeOf(t), node), form: null })); setNode(null) } }
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (room || m.menu || /^(INPUT|SELECT|TEXTAREA)$/.test((e.target as HTMLElement).tagName) && (e.target as HTMLInputElement).type !== 'checkbox') return
      const k = e.key, mod = e.ctrlKey || e.metaKey, far = e.shiftKey ? 10 : 1, go: Record<string, P2> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }
      if (k === 'Escape') { if (opened) { setEdit(null); setNode(null) } else pick([]) }
      else if (k === 'Delete' || k === 'Backspace') { if (opened) dropNode(); else if (picked.length) gone() }
      else if (go[k] && picked.length && flat && !opened) { e.preventDefault(); put(shift(foam, picked, go[k][0] * nudge * far, go[k][1] * nudge * far), 'nudge') }
      else if (mod && k.toLowerCase() === 'd' && picked.length) { e.preventDefault(); copied() }
      else if (mod && k.toLowerCase() === 'a') { e.preventDefault(); pick(foam.items.map(i => i.id)) }
      else if (!mod && k.toLowerCase() === 'r' && picked.length && board) put(turned(foam, board, picked, e.shiftKey ? 15 : 90))
      else if (!mod && k.toLowerCase() === 'f' && flat) stage.current?.fit()
    }
    addEventListener('keydown', key); return () => removeEventListener('keydown', key)
  })

  // The solid view, newest only.
  const [solid, setSolid] = useState<{ of: Foam; shown: Shown[] } | null>(null), [slow, setSlow] = useState(''), want = useRef<Foam | null>(null), going = useRef(false), drawn = useRef(false)
  useEffect(() => {
    if (flat || room || !board) return
    want.current = foam
    if (going.current) return
    going.current = true
    void (async () => {
      while (want.current) {
        const f = want.current; want.current = null
        try { setSolid({ of: f, shown: (await mesher.call<{ shown: Shown[] }>('build', { parts: core.solid(f, false, null), refs: [] })).shown }); setSlow('') } catch (e) { setSlow((e as Error).message) }
      }
      going.current = false
    })()
  }, [flat, room, foam]) // eslint-disable-line
  useEffect(() => { view?.grips(null); view?.select(null); if (view && !drawn.current) view.show([], [1, 1, 1]) }, [view])
  useEffect(() => {
    if (!view || !solid || flat) return
    view.show(solid.shown, [solid.of.w, solid.of.d, solid.of.h], true)
    if (!drawn.current) { drawn.current = true; view.look('iso') }
  }, [view, solid, flat])
  useEffect(() => { m.setDims(flat || room ? [] : [foam.w, foam.d, foam.h].map(mm => ({ mm, edit: true }))) }, [flat, room, foam.w, foam.d, foam.h]) // eslint-disable-line
  m.onDim.current = (k, mm) => s({ [['w', 'd', 'h'][k]]: Math.min(k === 2 ? 300 : 3000, Math.max(k === 2 ? 3 : 30, mm)) })

  // Dragging from the list onto the foam, or a click to put it in an open place.
  const carry = useRef<{ t: FoamTool; from: P2; next: Foam | null; id: string } | null>(null)
  const lift = (t: FoamTool) => (e: Press) => {
    if (e.button || !(e.target as Element).closest('.thumb')) return
    e.preventDefault(); carry.current = { t, from: [e.clientX, e.clientY], next: null, id: '' }
    const item = itemOf(foam, t)
    const move = (e: PointerEvent) => {
      const c = carry.current; if (!c || Math.hypot(e.clientX - c.from[0], e.clientY - c.from[1]) < 5) return
      const st = stage.current
      c.id = item.id
      if (!st?.holds(e)) { c.next = null; setTrial(null); return }
      const q = st.at(e); c.next = { ...foam, items: [...foam.items, { ...item, x: q[0], y: foam.d - q[1] }] }; setTrial(c.next)
    }
    const stop = () => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', cancel); carry.current = null }
    const up = () => { const c = carry.current; stop(); if (c?.next) { put(c.next); pick([item.id]) } else if (c && !c.id) add(t); else setTrial(null) }, cancel = () => { stop(); setTrial(null) }
    addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', cancel)
  }
  const add = (t: FoamTool) => { const r = drop(core, foam, t); put(r.foam); pick([r.id]); m.setMessage(r.full ? `There is no open space for ${t.name}, so it’s in the middle.` : '') }
  const arrange = () => { try { const r = core.pack(foam); put({ ...foam, items: r.items }); m.setMessage(r.left.length ? `${r.left.length} didn’t fit. They stayed where they were.` : '') } catch (e) { m.setMessage((e as Error).message) } }
  const fromPhoto = (tools: FoamTool[], items: FoamItem[] | null, size: P2 | null) => {
    const next: Foam = { ...foam, ...(size ? { w: size[0], d: size[1] } : {}), tools: [...foam.tools, ...tools] }
    const placed = (items ?? []).map(i => ({ ...i, depth: depthFor(next, tools.find(t => t.id === i.tool)!.thick), clear: next.fit ?? (next.make === 'print' ? 0.5 : 1) }))
    put({ ...next, items: [...foam.items, ...placed] }); setRoom(false); setFlat(true); pick(placed.map(i => i.id)); stage.current?.fit()
    m.setMessage(items ? '' : 'Drag your tools onto the foam, or click one to drop it in an open place.')
  }

  const run = async (k: Kind) => {
    const up = k.toUpperCase(), name = `foam-${[foam.w, foam.d, foam.h].map(v => Math.round(v)).join('x')}`
    setJob({ busy: 'Building and checking' })
    try {
      const open = notes.filter(n => n.level === 'warn').length, warn: Tested[] = open ? [{ ok: false, text: `${open} ${open === 1 ? 'warning is' : 'warnings are'} still open on the board` }] : []
      if (k === 'dxf' || k === 'svg' || k === 'pdf') {
        const text = core.sheet(foam, k, p.unit === 'in')
        download(`${name}${k === 'pdf' ? '-paper-test' : ''}.${k}`, text, { dxf: 'image/vnd.dxf', svg: 'image/svg+xml', pdf: 'application/pdf' }[k])
        const levels = board!.levels.map(l => l.through ? 'through' : `${show(l.depth)} ${p.unit}`), say = k === 'pdf' ? 'Prints at true size. Check the 100 mm line with calipers first' : k === 'dxf' ? `Drawn in ${p.unit === 'in' ? 'inches' : 'millimetres'}, with true arcs` : 'Drawn in millimetres'
        setJob({ ok: true, name: up, checks: [{ ok: true, text: say }, ...(k === 'pdf' ? [] : [{ ok: true, text: `One layer for each depth: ${levels.join(', ') || 'none yet'}` }]), ...warn] })
        return
      }
      const [bw, bd] = p.printer, big = k !== 'step' && tiles && !(foam.w <= bw && foam.d <= bd || foam.w <= bd && foam.d <= bw), parts = core.solid(foam, true, big ? [bw - 2, bd - 2] : null)
      const r = await prepare(parts, false)
      if (r.ok) {
        if (k === 'step') download(name + '.step', r.step, 'model/step')
        else if (k === '3mf') download(name + '.3mf', threemf(r.items) as BlobPart, 'model/3mf')
        else if (r.items.length === 1) download(name + '.stl', stl(r.items[0].mesh) as BlobPart, 'model/stl')
        else download(name + '-stl.zip', zipSync({ ...Object.fromEntries(r.items.map(i => [slug(i.name) + '.stl', stl(i.mesh)])), 'read me.txt': strToU8(`${r.items.length} pieces, counted from the front left, across and then back.\nThey butt together. All sizes are in millimetres.`) }) as BlobPart, 'application/zip')
      }
      setJob({ ok: r.ok, name: up, checks: [...r.checks, ...(big ? [{ ok: true, text: `Split into ${parts.length} pieces to fit your printer` }] : []), ...(k !== 'step' && foam.h > p.printer[2] ? [{ ok: false, text: 'It is taller than your printer can build' }] : []), ...warn] })
    } catch (e) { setJob({ checks: [{ ok: false, text: (e as Error).message }], ok: false, name: up }) }
  }
  useEffect(() => { if (m.menu) setJob(null) }, [m.menu])

  if (room) return <PhotoRoom core={core} foam={foam} unit={p.unit} read={m.read} show={show} file={file} close={() => setRoom(false)} add={fromPhoto} />

  const own = item && now.labels.find(l => l.of === item.id), shapes = foam.tools.filter(t => t.form).length, size = tool && measure(tool), most = foam.h - floorOf(foam)
  const area = board?.cuts.length ?? 0, D = { ...L, max: 3000 }
  const name = (t: string) => { if (!item) return; const labels = own ? t.trim() ? foam.labels.map(l => l.id === own.id ? { ...l, text: t } : l) : foam.labels.filter(l => l.id !== own.id) : t.trim() ? [...foam.labels, { id: newId(), text: t, of: item.id, x: 0, y: 0, turn: 0, size: 7 }] : foam.labels; put({ ...foam, labels }) }
  return <>
    {flat && <BoardView foam={now} board={board ?? last.current} sel={picked} setSel={pick} live={setTrial} done={put} edit={opened} setEdit={id => id && reshape(id)} node={node} setNode={setNode} stage={stage} bad={bad} light={fold(foam.top_color) > 130} />}
    {!flat && slow && <div className="stop"><Icon n="warn" />{slow}</div>}
    <div className="bar tools"><div className="seg" role="group" aria-label="View"><button type="button" aria-pressed={flat} onClick={() => setFlat(true)}>Layout</button><button type="button" aria-pressed={!flat} onClick={() => setFlat(false)}>3D</button></div>
      {opened ? <><span>Drag points. Double-click an edge to add one</span>{node !== null && <button type="button" className="btn" onClick={dropNode}>Delete point</button>}<button type="button" className="btn p" onClick={() => { setEdit(null); setNode(null) }}>Done</button></>
        : <><button type="button" className="btn" disabled={!foam.items.length || !flat} title="Finds a place for every tool, biggest first" onClick={arrange}>Arrange all</button><button type="button" className="ib card1" aria-label="Fit to view" title="Fit to view (F)" onClick={() => flat ? stage.current?.fit() : view?.look('iso')}><Icon n="fit" /></button></>}
      {m.message && <span role="status">{m.message}</span>}</div>

    <aside className="card left" aria-label="Foam and tools"><h2>Foam insert</h2>
      <div className="scroll">
        <div className="sec"><button type="button" className="btn p" onClick={() => { setFile(null); setRoom(true) }}><Icon n="camera" s={16} />Add tools from a photo</button></div>
        <div className="sec">
          <Length label="Length, left to right" mm={foam.w} set={w => s({ w }, 'w')} min={30} {...D} /><Length label="Width, front to back" mm={foam.d} set={d => s({ d }, 'd')} min={30} {...D} /><Length label="Thickness" mm={foam.h} set={h => s({ h }, 'h')} min={3} {...L} max={300} />
          <label className="f"><span>Use a common size</span><select value="" onChange={e => { const [k, v] = e.target.value.split(':'); if (k === 's') s({ w: stock[+v][1], d: stock[+v][2] }); if (k === 't') s({ h: +v }); if (k === 'd') { const o = shelves(p).find(o => o.id === v); if (o) s({ w: o.drawer.width - 2, d: o.drawer.depth - 2 }) } }}>
            <option value="">Choose</option><optgroup label="Kaizen thickness">{[20, 30, 57].map(t => <option key={t} value={`t:${t}`}>{show(t)} {p.unit}</option>)}</optgroup><optgroup label="Sheet">{stock.map((o, i) => <option key={o[0]} value={`s:${i}`}>{o[0]}</option>)}</optgroup><optgroup label={`Your drawers, less ${show(2)} ${p.unit}`}>{shelves(p).map(o => <option key={o.id} value={`d:${o.id}`}>{o.name}</option>)}</optgroup></select></label>
        </div>
        <Section title="Colors and corners" sum={foam.top > 0 ? 'Two colors' : 'One color'}>
          <Check label="Second color under the top" on={foam.top > 0} set={on => s({ top: on ? 3 : 0 })} hint="Empty places then stand out" />
          {foam.top > 0 && <Length label="Top color thickness" mm={foam.top} set={top => s({ top }, 'top')} min={0.5} max={Math.max(1, foam.h - 1)} {...L} />}
          <Color label="Top color" value={foam.top_color} set={top_color => s({ top_color }, 'tc')} />{foam.top > 0 && <Color label="Under it" value={foam.base_color} set={base_color => s({ base_color }, 'bc')} />}
          <Length label="Corner radius" mm={foam.corner} set={corner => s({ corner }, 'corner')} max={Math.min(foam.w, foam.d) / 2 - 1} {...L} />
        </Section>
        <Section title="How it’s made" sum={foam.make === 'print' ? '3D printed' : foam.bit ? 'Router' : 'Cut foam'}>
          <Pick label="Made from" value={foam.make} set={make => s({ make, fit: undefined })} options={[['foam', 'Foam'], ['print', '3D print']]} hint="Sets how thin walls and floors may be" />
          <Length label="Smallest cutter" mm={foam.bit} set={bit => s({ bit }, 'bit')} auto="Knife" max={50} hint="Diameter of the router bit. Inside corners get its radius. Leave it empty for a knife, laser or printer" {...L} />
          <Length label="Room around new tools" mm={foam.fit ?? (foam.make === 'print' ? 0.5 : 1)} set={fit => s({ fit }, 'fit')} max={20} {...L} />
          <Length label="Least foam between" mm={foam.web} set={web => s({ web }, 'web')} auto={`Auto, ${show(board?.web ?? 6.4)}`} max={100} hint="Deeper pockets need thicker walls between them" {...L} />
          <Length label="Label depth" mm={foam.label_depth} set={label_depth => s({ label_depth }, 'ld')} min={0.2} max={foam.h / 2} {...L} />
        </Section>
        <div className="sec"><b>Add a shape or text</b><div className="adds four">{([['rect', 'Box'], ['round', 'Circle'], ['slot', 'Slot']] as const).map(([k, n]) => <button type="button" className="btn" key={k} title="For small parts, finger room or anything else" onClick={() => add(shape(k, shapes + 1))}>{n}</button>)}
          <button type="button" className="btn" onClick={() => { const id = newId(); put({ ...foam, labels: [...foam.labels, { id, text: 'Label', of: null, x: foam.w / 2, y: foam.d / 2, turn: 0, size: 10 }] }); pick([id]) }}>Text</button></div></div>
        <div className="sec tray"><b>My tools</b>{!foam.tools.length && <p className="mut">Your traced tools gather here. Drag one onto the foam as often as you like.</p>}
          {foam.tools.map(t => { const n = foam.items.filter(i => i.tool === t.id).length, [w, l] = measure(t); return <div key={t.id} className="toolrow" onPointerDown={lift(t)}><button type="button" className="thumb" title="Drag it onto the foam, or click to drop it in an open place" onKeyDown={e => { if (e.key === 'Enter') add(t) }}><Thumb tool={t} /><span><b>{t.name}</b><small className="num">{show(l)} × {show(w)}{n ? ` · ${n} placed` : ''}</small></span></button>
            <button type="button" className="ib" aria-label={`Remove ${t.name}`} title={n ? 'Remove it here and from the foam' : 'Remove'} onClick={() => { const ids = foam.items.filter(i => i.tool === t.id).map(i => i.id), f = remove(foam, ids); put({ ...f, tools: f.tools.filter(o => o.id !== t.id) }) }}><Icon n="close" s={13} /></button></div> })}
        </div>
      </div>
    </aside>

    <aside className="card right" aria-label="Selected pocket"><h2>{item ? tool?.form ? 'Shape' : 'Tool pocket' : label ? 'Text' : picked.length ? `${picked.length} selected` : 'Pockets'}</h2>
      <div className="scroll">
        {!picked.length && <div className="sec"><p className="mut">{foam.items.length ? 'Click a tool on the foam to set how deep it goes, how tightly it fits and where your fingers go.' : 'Start with a photo of your tools, or add a shape.'}</p></div>}
        {item && tool && size && <>
          <div className="sec"><label className="f"><span>Name</span><span className="in"><Entry text label="Name" value={tool.name} parse={t => !!t.trim() && t.length <= 60} onDone={t => put(retool(foam, tool.id, { name: t.trim() }))} /></span></label>
            {tool.form ? <><Length label={tool.form.kind === 'round' ? 'Diameter' : 'Width'} mm={tool.form.w} min={2} set={w => put(retool(foam, tool.id, { form: { ...tool.form!, w, ...(tool.form!.kind === 'round' ? { l: w } : {}) } }), 'fw')} {...D} />{tool.form.kind !== 'round' && <Length label="Length" mm={tool.form.l} min={2} set={l => put(retool(foam, tool.id, { form: { ...tool.form!, l } }), 'fl')} {...D} />}{tool.form.kind === 'rect' && <Length label="Corner radius" mm={tool.form.r} max={Math.min(tool.form.w, tool.form.l) / 2} set={r => put(retool(foam, tool.id, { form: { ...tool.form!, r } }), 'fr')} {...L} />}</>
              : <><Length label="Measured length" mm={+size[1].toFixed(3)} min={2} hint="Measure the tool with calipers and type it here. The whole outline follows" set={v => { const k = v / size[1]; put(retool(foam, tool.id, { outline: tool.outline.map(q => [q[0] * k, q[1] * k, q[2]]), pic: tool.pic && { ...tool.pic, area: tool.pic.area.map(a => a * k) as typeof tool.pic.area } })) }} {...D} /><p className="f"><span>Width</span><span className="num end">{show(size[0])} {p.unit}</span></p>
                <Length label="Tool thickness" mm={tool.thick} set={thick => put(retool(foam, tool.id, { thick }), 'thick')} max={300} auto="Not known" {...L} /></>}
          </div>
          <div className="sec"><b>Pocket</b>
            {item.depth > 0 && <Length label="Depth" mm={item.depth} min={0.5} max={foam.h} set={depth => put(change(foam, [item.id], { depth: depth >= foam.h ? 0 : depth }), 'depth')} {...L} />}
            <Check label="Cut all the way through" on={item.depth <= 0} set={on => put(change(foam, [item.id], { depth: on ? 0 : depthFor(foam, tool.thick) }))} />
            {item.depth > 0 && <div className="pair even">{tool.thick > 0 && <><button type="button" className="btn" title="As deep as the tool is thick" disabled={tool.thick > most} onClick={() => put(change(foam, [item.id], { depth: +tool.thick.toFixed(2) }))}>Flush</button><button type="button" className="btn" title="Half of the tool stands out" onClick={() => put(change(foam, [item.id], { depth: depthFor(foam, tool.thick / 2) }))}>Half</button></>}<button type="button" className="btn" title={`Leaves ${show(floorOf(foam))} ${p.unit} of foam`} onClick={() => put(change(foam, [item.id], { depth: most }))}>Deepest</button></div>}
            <Length label="Room around it" mm={item.clear} max={20} set={clear => put(change(foam, [item.id], { clear }), 'clear')} hint="Added on every side" {...L} />
          </div>
          <div className="sec"><Pick label="Finger notch" value={item.grip} set={grip => put(change(foam, [item.id], { grip }))} options={[['none', 'None'], ['both', 'Both sides'], ['left', 'Left side'], ['right', 'Right side']]} />
            {item.grip !== 'none' && <><Length label="Notch width" mm={item.grip_d} min={8} max={80} set={grip_d => put(change(foam, [item.id], { grip_d }), 'gd')} {...L} /><label className="f"><span>Along the tool</span><input type="range" min={0} max={100} value={item.grip_at * 100} aria-label="Notch position along the tool" onChange={e => put(change(foam, [item.id], { grip_at: +e.target.value / 100 }), 'ga')} /></label></>}
          </div>
          <div className="sec"><label className="f"><span>Label</span><span className="in"><Entry text label="Label" value={own?.text ?? ''} placeholder="None" parse={t => t.length <= 60} onDone={name} /></span></label>{own && <Length label="Letter height" mm={own.size} min={2} max={100} set={size => put(relabel(foam, own.id, { size }), 'ls')} {...L} />}{own && <FontPick label="Font, all text" value={foam.font ?? 'plex'} set={font => put({ ...foam, font })} />}</div>
          <div className="sec"><Length label="From the left" mm={+item.x.toFixed(3)} min={-3000} set={x => put(change(foam, [item.id], { x }), 'x')} {...D} /><Length label="From the front" mm={+item.y.toFixed(3)} min={-3000} set={y => put(change(foam, [item.id], { y }), 'y')} {...D} /><Count label="Turned, degrees" value={+item.turn.toFixed(1)} min={0} max={360} step={0.1} set={turn => put(change(foam, [item.id], { turn: turn % 360 }), 'turn')} />
            <div className="pair even"><button type="button" className="btn" onClick={() => board && put(turned(foam, board, picked, 90))}>Turn 90°</button><button type="button" className="btn" onClick={() => put(change(foam, [item.id], { flip: !item.flip }))}>Mirror</button></div>
            <div className="pair even"><button type="button" className="btn" onClick={() => reshape(item.id)}>Edit outline</button><button type="button" className="btn" title="A page with just this pocket, at true size" onClick={() => { try { download(`${slug(tool.name)}-paper-test.pdf`, core.sheet(foam, 'pdf', p.unit === 'in', item.id), 'application/pdf') } catch (e) { m.setMessage((e as Error).message) } }}>Paper test</button></div></div>
        </>}
        {label && <div className="sec"><label className="f"><span>Text</span><span className="in"><Entry text label="Text" value={label.text} parse={t => !!t.trim() && t.length <= 60} onDone={text => put(relabel(foam, label.id, { text }))} /></span></label><Length label="Letter height" mm={label.size} min={2} max={100} set={size => put(relabel(foam, label.id, { size }), 'ls')} {...L} /><FontPick label="Font, all text" value={foam.font ?? 'plex'} set={font => put({ ...foam, font })} /><Count label="Turned, degrees" value={+label.turn.toFixed(1)} min={0} max={360} step={0.1} set={turn => put(relabel(foam, label.id, { turn: turn % 360 }), 'lt')} /></div>}
        {pockets.length > 1 && board && <div className="sec"><b>Line up</b><div className="adds">{([['left', 'Left edges'], ['back', 'Back edges'], ['center', 'Middles, across'], ['middle', 'Middles, along'], ['right', 'Right edges'], ['front', 'Front edges'], ['across', 'Space across'], ['down', 'Space along']] as const).map(([k, n]) => <button type="button" className="btn" key={k} onClick={() => put(lineUp(foam, board, pockets, k))}>{n}</button>)}</div>
          <Length label="Depth for all" mm={foam.items.find(i => i.id === pockets[0])!.depth} min={0.5} max={foam.h} set={depth => put(change(foam, pockets, { depth: depth >= foam.h ? 0 : depth }), 'depth')} {...L} /><Length label="Room for all" mm={foam.items.find(i => i.id === pockets[0])!.clear} max={20} set={clear => put(change(foam, pockets, { clear }), 'clear')} {...L} /></div>}
        {picked.length > 0 && <div className="sec"><div className="pair even"><button type="button" className="btn" title="Ctrl+D" onClick={copied}>Copy</button><button type="button" className="btn" title="Delete" onClick={gone}>Remove</button></div></div>}
      </div>
      <div className="checks" role="status">{error ? <Line n="warn" t={said(error)} /> : notes.length ? notes.slice(0, 30).map((n, i) => <Line key={i} n={n.level} t={said(n.text)} onClick={() => { pick(n.ids); setFlat(true) }} />) : <Line n={foam.items.length ? 'ok' : 'info'} t={foam.items.length ? 'Walls, floors and edges are thick enough' : 'Nothing is cut yet'} />}</div>
    </aside>

    <footer><span>Foam <b className="num">{[foam.w, foam.d, foam.h].map(show).join(' × ')} {p.unit}</b></span><span>Pockets <b className="num">{area}</b></span><span className="end">{flat ? 'Drag to move, Shift to select several, scroll to zoom' : solid?.of === foam ? 'Solid view' : 'Building'}</span></footer>

    {m.menu && <Sheet<Kind> options={[['dxf', 'DXF', 'For routers, lasers, knives'], ['step', 'STEP', 'Solid model for CAD and CAM'], ['stl', 'STL', 'For 3D printing'], ['3mf', '3MF', 'For 3D printing'], ['svg', 'SVG', 'For drawing programs'], ['pdf', 'Paper', 'True-size PDF to test the fit first']]} ready={!!board && !error} run={k => void run(k)} job={job}
      close={() => m.setMenu(false)} printer={p.printer} setPrinter={(printer, t) => set({ ...p, printer }, t)} {...L}>
      <Check label="Split to fit my printer" on={tiles} set={setTiles} hint="Only for STL and 3MF, and only when it is too big" />
      <p className="mut sm">The outlines are the finished pocket edges, so let your CAM program offset for the cutter. If you use a laser, never cut PVC foam, and stay with the machine because foam can catch fire.</p></Sheet>}
  </>
}
