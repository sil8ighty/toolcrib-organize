import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import type { Core } from '../engine/core.ts'
import type { Foam, FoamItem, FoamTool, Found, Known, P2, PhotoView, Quad, Rect, Trace, Traced } from '../engine/types.ts'
import { tracer } from '../engine/workers.ts'
import { Check, Entry, Icon, Length, type Read } from '../fields.tsx'
import { Line } from '../shared.tsx'
import type { Unit } from '../state.ts'
import { coins, like, lying, openPhoto, ovalPath, sheets, type Photo } from './photo.ts'
import { putPic } from './pics.ts'
import { bounds } from './outline.ts'
import { Stage, under, type StageRef } from './Stage.tsx'

/** Pictures dropped or pasted anywhere on the foam page land here. */
export type Drop = { file: File; at: number }
type Pick = { trace: Trace; on: boolean; name: string; thick: number; straight: boolean }
const KEEP = 'toolcrib-organizer-scale'
const newId = () => crypto.randomUUID?.() ?? Math.random().toString(36).slice(2) + Date.now().toString(36)
const middleOf = (t: Trace): P2 => [t.oval[0], t.oval[1]]
const round = (t: Trace) => t.oval[5] < 0.035 && t.oval[3] / t.oval[2] > 0.65

export function PhotoRoom(p: { core: Core; foam: Foam; unit: Unit; read: Read; show: (mm: number) => string; file: Drop | null; close: () => void; add: (tools: FoamTool[], items: FoamItem[] | null, size: P2 | null) => void }) {
  const { core, foam, unit, show } = p, L = { unit, read: p.read }
  const [photo, setPhoto] = useState<Photo | null>(null), [file, setFile] = useState<File | null>(null), [quarter, setQuarter] = useState(0), [busy, setBusy] = useState(''), [error, setError] = useState('')
  const saved = useMemo(() => { try { return JSON.parse(localStorage.getItem(KEEP) ?? '{}') } catch { return {} } }, [])
  // What the scale comes from: a coin, a sheet, the foam itself or a known length.
  const [by, setBy] = useState<string>(saved.by ?? 'us25'), [own, setOwn] = useState<{ d: number; w: number; l: number; mm: number }>({ d: 25, w: 200, l: 300, mm: 100, ...saved.own })
  useEffect(() => { try { localStorage.setItem(KEEP, JSON.stringify({ by, own })) } catch { /* storage is full */ } }, [by, own])
  const [known, setKnown] = useState<Known | null>(null), [height, setHeight] = useState(0), [within, setWithin] = useState(true)
  const [found, setFound] = useState<Found | null>(null), [first, setFirst] = useState<Found | null>(null), [picks, setPicks] = useState<Pick[]>([]), [sense, setSense] = useState(50), [thick, setThick] = useState(12), [detail, setDetail] = useState(0.2)
  const [tool, setTool] = useState<'pick' | 'add' | 'cut'>('pick'), [brush, setBrush] = useState(24), marks = useRef<Uint8Array | null>(null), [strokes, setStrokes] = useState<{ kind: 1 | 2; r: number; pts: P2[] }[]>([]), [stroke, setStroke] = useState<{ kind: 1 | 2; r: number; pts: P2[] } | null>(null)
  const stage = useRef<StageRef>(null), [hover, setHover] = useState<P2 | null>(null), [hot, setHot] = useState(-1), framed = useRef<Photo | null>(null)

  const coin = coins.find(c => c[0] === by), sheet = sheets.find(s => s[0] === by), flat = !!sheet || by === 'foam' || by === 'rect'
  const real: P2 = sheet ? [sheet[2], sheet[3]] : by === 'foam' ? [foam.w, foam.d] : [own.w, own.l], dia = coin ? coin[2] : own.d, coinT = coin ? coin[3] : 1.5

  /** Turns the size to suit how a sheet lies in the photo. The foam keeps its own way round. */
  const asRect = (q: Quad): Known => { const [w, l] = real, turn = by !== 'foam' && lying(q) !== w > l; return { kind: 'rect', pts: q, w: turn ? l : w, l: turn ? w : l } }

  const run = useRef(0)
  const open = async (f: File, turn: number) => {
    const n = ++run.current
    setBusy('Opening the photo'); setError('')
    try {
      const next = await openPhoto(f, turn)
      if (n !== run.current) return
      if (photo) URL.revokeObjectURL(photo.url)
      setFile(f); setQuarter(turn); setPhoto(next); setKnown(null); setFound(null); setFirst(null); setPicks([]); setStrokes([]); marks.current = null; stage.current?.fit()
      // The worker gets its own copy, so nothing here has to keep it.
      await tracer.call('load', { rgba: next.rgba, w: next.w, h: next.h })
      setBusy('Looking for your tools')
      const all = await tracer.call<Found>('find', { inside: [], skip: [], sense: 0.5, marks: null })
      if (n === run.current) { setFirst(all); setBusy('') }
    } catch (e) { if (n === run.current) { setBusy(''); setError((e as Error).message) } }
  }
  useEffect(() => { if (p.file) void open(p.file.file, 0) }, [p.file]) // eslint-disable-line

  // A first guess at the scale: the roundest thing for a coin, the best fitting four corners for a sheet.
  useEffect(() => {
    if (!photo || !first && !error) return
    let on = true
    const { w, h } = photo
    if (flat) {
      const q = [...first?.quads ?? []].filter(q => like(q, ...real) > 0.8)[0]
      const pts: Quad = q ?? [[w * 0.2, h * 0.15], [w * 0.8, h * 0.15], [w * 0.8, h * 0.85], [w * 0.2, h * 0.85]]
      setKnown(asRect(pts))
      if (q) void tracer.call<Quad>('settle', { pts: q }).then(s => { if (on) setKnown(asRect(s)) }).catch(() => {})
    } else if (by === 'line') setKnown({ kind: 'line', pts: [[w * 0.3, h * 0.5], [w * 0.7, h * 0.5]], mm: own.mm })
    else {
      const c = [...first?.pieces ?? []].filter(t => round(t) && !t.clipped).sort((a, b) => a.oval[5] - b.oval[5])[0]
      const [x, y, a, b, rot] = c ? c.oval : [w / 2, h / 2, w / 14, w / 14, 0]
      setKnown({ kind: 'coin', at: [x, y], a, b, rot, d: dia, t: coinT })
    }
    return () => { on = false }
  }, [photo, first, by, foam.w, foam.d]) // eslint-disable-line
  useEffect(() => { setKnown(k => !k ? k : k.kind === 'coin' ? { ...k, d: dia, t: coinT } : k.kind === 'line' ? { ...k, mm: own.mm } : asRect(k.pts)) }, [own.d, own.w, own.l, own.mm]) // eslint-disable-line

  const { view, wrong } = useMemo((): { view: PhotoView | null; wrong: string } => {
    if (!photo || !known) return { view: null, wrong: '' }
    try { return { view: core.view(known, { w: photo.w, h: photo.h, f35: photo.f35, height: height || null }), wrong: '' } } catch (e) { return { view: null, wrong: (e as Error).message } }
  }, [core, photo, known, height])

  // Look again whenever what was asked changes. Only the newest question counts.
  const region = known?.kind === 'rect' ? known.pts : null, onSheet = !!region && within && by !== 'card'
  const skip = known?.kind === 'coin' ? [ovalPath(...known.at, known.a, known.b, known.rot)] : region && !onSheet ? [region] : []
  const asked = JSON.stringify([onSheet ? region : [], skip, sense, strokes.length])
  useEffect(() => {
    if (!photo || !first || !known) return
    let on = true
    const wait = setTimeout(async () => {
      setBusy('Looking for your tools')
      try {
        const f = await tracer.call<Found>('find', { inside: onSheet ? region : [], skip, sense: sense / 100, marks: marks.current?.slice().buffer ?? null })
        if (on) { setFound(f); setError(''); setBusy('') }
      } catch (e) { if (on) { setBusy(''); setError((e as Error).message) } }
    }, 250)
    return () => { on = false; clearTimeout(wait) }
  }, [asked, photo, first]) // eslint-disable-line

  // Names and choices stay with a tool when it is found again.
  useEffect(() => {
    if (!found || !photo) return
    // The first look at a photo goes straight to the tools.
    if (framed.current !== photo && found.pieces.length) {
      framed.current = photo
      const all = [...found.pieces.filter(t => !t.clipped).flatMap(t => t.pts), ...(known?.kind === 'coin' ? skip[0] : known?.pts ?? [])], xs = all.map(q => q[0]), ys = all.map(q => q[1]), r = photo.w * 0.02
      if (all.length) stage.current?.fit([Math.max(0, Math.min(...xs) - r), Math.max(0, Math.min(...ys) - r), Math.min(photo.w, Math.max(...xs) + r), Math.min(photo.h, Math.max(...ys) + r)])
    }
    setPicks(old => {
      let n = 0
      const used = new Set<Pick>(), marked = strokes.at(-1), big = photo.w * photo.h
      return [...found.pieces].sort((a, b) => a.oval[0] - b.oval[0]).map(trace => {
        const [x, y] = middleOf(trace), was = old.filter(o => !used.has(o)).find(o => { const [a, b] = middleOf(o.trace), r = Math.sqrt(Math.max(trace.area, o.trace.area)); return Math.hypot(a - x, b - y) < r * 0.6 && Math.min(trace.area, o.trace.area) / Math.max(trace.area, o.trace.area) > 0.3 })
        n++
        if (was) { used.add(was); return { ...was, trace } }
        return { trace, on: trace.area < big * 0.45 && (!trace.clipped || onSheet && trace.oval[3] > photo.w / 150 && trace.area > big * 0.001) || !!marked && old.length > 0, name: `Tool ${n}`, thick: 0, straight: false }
      })
    })
  }, [found]) // eslint-disable-line

  const sized = useMemo(() => picks.map(k => { if (!view) return null; try { return core.shape(view, k.trace.pts, k.thick || thick, detail, k.straight) } catch { return null } }), [core, view, picks, thick, detail])
  const good = picks.map((k, i) => ({ k, s: sized[i], i })).filter((o): o is { k: Pick; s: Traced; i: number } => o.k.on && !!o.s)

  const change = (i: number, c: Partial<Pick>) => setPicks(picks.map((k, j) => j === i ? { ...k, ...c } : k))
  const paint = (s: { kind: 1 | 2; r: number; pts: P2[] }) => {
    const { w, h } = photo!, m = marks.current ??= new Uint8Array(w * h), dot = (x: number, y: number) => {
      for (let j = Math.max(0, Math.ceil(y - s.r)); j < Math.min(h, y + s.r); j++) { const r = Math.sqrt(Math.max(0, s.r ** 2 - (j - y) ** 2)); m.fill(s.kind, j * w + Math.max(0, Math.min(w, Math.ceil(x - r))), j * w + Math.max(0, Math.min(w, Math.ceil(x + r)))) }
    }
    s.pts.forEach((q, i) => { const a = s.pts[Math.max(0, i - 1)], n = Math.max(1, Math.ceil(Math.hypot(q[0] - a[0], q[1] - a[1]) / (s.r / 2))); for (let k = 1; k <= n; k++) dot(a[0] + (q[0] - a[0]) * k / n, a[1] + (q[1] - a[1]) * k / n) })
  }
  const undoStroke = () => { const rest = strokes.slice(0, -1); marks.current = null; if (rest.length) rest.forEach(paint); setStrokes(rest) }

  // Handles of the scale, or a brush stroke.
  const grab = useRef<{ kind: string; i: number; from: P2; was: Known } | null>(null)
  const down = (at: P2, e: { target: EventTarget }, px: number) => {
    const g = (e.target as Element).closest<SVGElement>('[data-grab]')
    if (g && known) { grab.current = { kind: g.dataset.grab!, i: +(g.dataset.i ?? 0), from: at, was: known }; return true }
    if (tool !== 'pick' && photo) { setStroke({ kind: tool === 'add' ? 1 : 2, r: Math.max(2, brush / 2 * px), pts: [at] }); return true }
    return false
  }
  const move = (at: P2) => {
    const g = grab.current
    if (stroke) { setStroke({ ...stroke, pts: [...stroke.pts, at] }); return }
    if (!g) return
    const { was } = g, dx = at[0] - g.from[0], dy = at[1] - g.from[1]
    setHover(g.kind === 'corner' && was.kind !== 'coin' ? [was.pts[g.i][0] + dx, was.pts[g.i][1] + dy] : null)
    if (g.kind === 'corner' && was.kind !== 'coin') setKnown({ ...was, pts: was.pts.map((q, i) => i === g.i ? [q[0] + dx, q[1] + dy] : q) } as Known)
    if (g.kind === 'coin' && was.kind === 'coin') setKnown({ ...was, at: [was.at[0] + dx, was.at[1] + dy] })
    if (g.kind === 'rim' && was.kind === 'coin') { const r = Math.max(5, Math.hypot(at[0] - was.at[0], at[1] - was.at[1])); setKnown({ ...was, a: r, b: r, rot: 0 }) }
  }
  const up = (_: P2, e: { clientX: number; clientY: number }, moved: boolean) => {
    const g = grab.current; grab.current = null; setHover(null)
    if (stroke) { paint(stroke); setStrokes([...strokes, stroke]); setStroke(null); return }
    if (g || moved || tool !== 'pick') return
    const i = under(e).closest<SVGElement>('[data-piece]')?.dataset.piece
    if (i !== undefined) change(+i, { on: !picks[+i].on })
  }
  const settle = async () => { if (known?.kind === 'rect') try { setKnown({ ...known, pts: await tracer.call<Quad>('settle', { pts: known.pts }) }) } catch (e) { setError((e as Error).message) } }

  const take = async (lay: 'tray' | 'laid' | 'fit') => {
    if (!photo || !view || !good.length) return
    setBusy('Cutting out the pictures')
    try {
      const tools: FoamTool[] = [], items: FoamItem[] = []
      for (const { k, s } of good) {
        const id = newId(), pic = newId(), t = k.thick || thick, b = bounds(s.outline), area: Rect = [b[0] - 1, b[1] - 1, b[2] + 1, b[3] + 1]
        const cut = await tracer.call<{ w: number; h: number; data: Uint8Array<ArrayBuffer> }>('lift', { view, at: s.at, turn: s.turn, up: t / 2, area, fine: Math.min(view.fine, 900 / (area[3] - area[1])) })
        const c = document.createElement('canvas'); c.width = cut.w; c.height = cut.h; c.getContext('2d')!.putImageData(new ImageData(new Uint8ClampedArray(cut.data.buffer), cut.w, cut.h), 0, 0)
        const blob = await new Promise<Blob | null>(ok => c.toBlob(ok, 'image/webp', 0.82))
        if (blob) await putPic(pic, blob)
        tools.push({ id, name: k.name.trim() || 'Tool', outline: s.outline, form: null, thick: t, pic: blob ? { id: pic, area } : undefined })
        items.push({ id: newId(), tool: id, x: s.at[0], y: s.at[1], turn: +(((s.turn % 360) + 360) % 360).toFixed(2) % 360, flip: false, depth: 0, clear: 0, grip: 'none', grip_d: 25, grip_at: 0.5 })
      }
      let size: P2 | null = null
      if (lay !== 'tray') {
        // A photo of the foam itself says exactly where each tool goes. Otherwise the group goes in the middle.
        const all = good.map(({ s }) => { const t = s.turn * Math.PI / 180; return s.outline.map(v => [s.at[0] + v[0] * Math.cos(t) - v[1] * Math.sin(t), s.at[1] + v[0] * Math.sin(t) + v[1] * Math.cos(t)]) }).flat()
        const lo = [0, 1].map(k => Math.min(...all.map(v => v[k]))), hi = [0, 1].map(k => Math.max(...all.map(v => v[k])))
        if (lay === 'fit') size = [0, 1].map(k => Math.ceil((hi[k] - lo[k] + 36) / 5) * 5) as P2
        const [w, d] = size ?? [foam.w, foam.d], exact = by === 'foam' && !size
        for (const i of items) { i.x += exact ? w / 2 : w / 2 - (lo[0] + hi[0]) / 2; i.y += exact ? d / 2 : d / 2 - (lo[1] + hi[1]) / 2 }
      }
      p.add(tools, lay === 'tray' ? null : items, size)
    } catch (e) { setBusy(''); setError((e as Error).message) }
  }

  const choose = useCallback((f?: File | null) => { if (f) void open(f, 0) }, [photo]) // eslint-disable-line
  const input = <input className="vh" type="file" accept="image/*,.heic,.heif" aria-label="Choose a photo" onChange={e => { choose(e.target.files?.[0]); e.target.value = '' }} />
  const path = (q: P2[]) => 'M' + q.map(v => `${v[0].toFixed(1)} ${v[1].toFixed(1)}`).join('L') + 'Z'
  const odd = known?.kind === 'rect' && !!view?.sure && Math.abs(view.stretch - 1) > 0.04, off = view ? view.error : 0, tall = good.some(o => (o.k.thick || thick) > 8)

  return <>
    {photo ? <Stage stage={stage} size={[photo.w, photo.h]} label="Photo" cursor={tool === 'pick' ? undefined : 'crosshair'} down={down} move={move} up={up}>{px => <>
      <image href={photo.url} width={photo.w} height={photo.h} />
      {onSheet && region && <path d={`M0 0H${photo.w}V${photo.h}H0Z${path(region)}`} fillRule="evenodd" className="veil" />}
      {picks.map((k, i) => <path key={i} data-piece={i} d={path(k.trace.pts)} className={'piece' + (k.on ? ' on' : '') + (hot === i ? ' hot' : '')} strokeWidth={(k.on ? 2.5 : 1.5) * px}><title>{k.on ? `${k.name}. Click to leave it out` : 'Click to use this one'}</title></path>)}
      {[...strokes, ...(stroke ? [stroke] : [])].map((s, i) => <path key={i} className={s.kind === 1 ? 'ink' : 'ink out'} strokeWidth={s.r * 2} d={'M' + (s.pts.length > 1 ? s.pts : [s.pts[0], s.pts[0]]).map(q => q.join(' ')).join('L')} />)}
      {known?.kind === 'coin' && <><ellipse data-grab="coin" className="ref" cx={known.at[0]} cy={known.at[1]} rx={known.a} ry={known.b} transform={`rotate(${known.rot * 180 / Math.PI} ${known.at[0]} ${known.at[1]})`} strokeWidth={2.5 * px} />
        <circle data-grab="rim" className="knob" cx={known.at[0] + known.a * Math.cos(known.rot)} cy={known.at[1] + known.a * Math.sin(known.rot)} r={6 * px} strokeWidth={2 * px} /></>}
      {known && known.kind !== 'coin' && <><path className="ref line" d={known.kind === 'rect' ? path(known.pts) : path(known.pts).slice(0, -1)} strokeWidth={2.5 * px} />
        {known.pts.map((q, i) => <g key={i}><circle data-grab="corner" data-i={i} className="far" cx={q[0]} cy={q[1]} r={20 * px} /><circle data-grab="corner" data-i={i} className="knob" cx={q[0]} cy={q[1]} r={7 * px} strokeWidth={2 * px} /><path className="cross" strokeWidth={px} d={`M${q[0] - 3 * px} ${q[1]}h${6 * px}M${q[0]} ${q[1] - 3 * px}v${6 * px}`} /></g>)}</>}
      {/* A magnifier, because a corner has to be placed to the pixel. */}
      {hover && (() => { const r = 62 * px, z = 4, cy = hover[1] - r * 1.6 < 0 ? hover[1] + r * 1.6 : hover[1] - r * 1.6; return <g className="loupe"><clipPath id="loupe"><circle cx={hover[0]} cy={cy} r={r} /></clipPath><g clipPath="url(#loupe)"><rect x={hover[0] - r} y={cy - r} width={2 * r} height={2 * r} fill="#000" /><image href={photo.url} width={photo.w * z} height={photo.h * z} x={hover[0] - hover[0] * z} y={cy - hover[1] * z} style={{ imageRendering: 'pixelated' }} /></g><circle cx={hover[0]} cy={cy} r={r} strokeWidth={2 * px} /><path strokeWidth={px} d={`M${hover[0] - r * 0.3} ${cy}h${r * 0.6}M${hover[0]} ${cy - r * 0.3}v${r * 0.6}`} /></g> })()}
    </>}</Stage>
      : <label className="drop"><Icon n="camera" s={34} /><b>Take or choose a photo of your tools</b><span>You can also drop one here or paste it with Ctrl+V. It stays on this device.</span>{input}<span className="btn p">Choose a photo</span>
        <ul><li>Lay the tools flat on a plain background of a different color.</li><li>Put a coin, a bank card or a sheet of paper beside them, or lay them right on your foam.</li><li>Hold the camera level, straight above and well back. Zoom in instead of moving closer.</li></ul></label>}

    {photo && <div className="bar tools"><div className="seg" role="group" aria-label="What a click does">{([['pick', 'Select'], ['add', 'Paint tool'], ['cut', 'Paint background']] as const).map(([k, n]) => <button type="button" key={k} aria-pressed={tool === k} onClick={() => setTool(k)}>{n}</button>)}</div>
      {tool !== 'pick' && <label className="slide"><span className="vh">Brush size</span><input type="range" min={6} max={90} value={brush} onChange={e => setBrush(+e.target.value)} title="Brush size" /></label>}
      {strokes.length > 0 && <button type="button" className="btn" onClick={undoStroke}><Icon n="undo" s={15} />Undo paint</button>}
      {busy && <span role="status">{busy}…</span>}</div>}

    <aside className="card left" aria-label="Photo settings">
      <h2>From a photo<button type="button" className="link" onClick={p.close}>Back to the foam</button></h2>
      <div className="scroll">
        {photo && <div className="sec"><div className="pair even"><label className="btn">{input}<Icon n="camera" s={15} />Another photo</label><button type="button" className="btn" onClick={() => file && void open(file, (quarter + 1) % 4)}><Icon n="redo" s={15} />Turn it</button></div></div>}
        <div className="sec"><b>1. Scale</b>
          <label className="f"><span>Known size</span><select value={by} onChange={e => setBy(e.target.value)}>
            <optgroup label="Coin">{coins.map(c => <option key={c[0]} value={c[0]}>{c[1]}</option>)}<option value="coin">Other round thing</option></optgroup>
            <optgroup label="Flat sheet">{sheets.map(s => <option key={s[0]} value={s[0]}>{s[1]}</option>)}<option value="rect">Other sheet</option></optgroup>
            <optgroup label="More"><option value="foam">The foam itself</option><option value="line">A length I measured</option></optgroup></select></label>
          {by === 'coin' && <Length label="Diameter" mm={own.d} set={d => setOwn({ ...own, d })} min={5} max={500} {...L} />}
          {by === 'rect' && <><Length label="Short side" mm={own.w} set={w => setOwn({ ...own, w })} min={10} max={3000} {...L} /><Length label="Long side" mm={own.l} set={l => setOwn({ ...own, l })} min={10} max={3000} {...L} /></>}
          {by === 'line' && <Length label="Distance between marks" mm={own.mm} set={mm => setOwn({ ...own, mm })} min={5} max={5000} {...L} />}
          <p className="mut sm">{by === 'line' ? 'Drag the two marks onto the ends of something you measured.' : flat ? by === 'foam' ? `Drag the corners onto the corners of your ${show(foam.w)} × ${show(foam.d)} ${unit} foam. Each tool is then cut where it lies.` : 'Drag the corners onto the corners of the sheet. This also corrects a tilted camera.' : 'The ring should sit on the coin. Drag it, or drag its edge to size it.'}</p>
          {photo && known?.kind === 'rect' && <><button type="button" className="btn" onClick={() => void settle()}>Snap corners to the edges</button>{by !== 'card' && <Check label="Tools are on the sheet" on={within} set={setWithin} />}</>}
          {photo && known?.kind === 'coin' && picks.some(k => round(k.trace)) && <p className="mut sm">Wrong one? <button type="button" className="link" onClick={() => { const l = [...first?.pieces ?? []].filter(round), n = l.findIndex(t => Math.hypot(t.oval[0] - known.at[0], t.oval[1] - known.at[1]) < 5), [x, y, a, b, rot] = l[(n + 1) % l.length].oval; setKnown({ ...known, at: [x, y], a, b, rot }) }}>Try the next round thing</button></p>}
          {wrong && <Line n="warn" t={wrong} />}
          {view && !odd && <Line n={off > 1.5 ? 'warn' : 'ok'} t={`Scale is good to about ±${show(Math.max(off, unit === 'in' ? 0.1 : 0.1))} ${unit} over ${show(200)} ${unit}${off > 1.5 ? '. For a better one, use a sheet of paper or zoom in on the tools' : ''}`} />}
          {odd && <Line n="warn" t={`The marked shape doesn’t look like ${show(real[0])} × ${show(real[1])} ${unit}. Check that size and the corners${by === 'foam' ? '. You set the foam’s size on the foam page' : ''}`} />}
          {view && view.tilt > (known?.kind === 'coin' ? 9 : 14) && <Line n="warn" t={`The camera was tilted about ${Math.round(view.tilt)}°. ${known?.kind === 'rect' ? 'That is corrected, but a level photo is better for tall tools.' : 'Use a sheet of paper, or take it again from straight above.'}`} />}
        </div>
        <div className="sec"><b>2. Tool height</b>
          <Length label="How thick they are" mm={thick} set={setThick} min={0} max={150} hint="Things closer to the camera look bigger. This takes that back out" {...L} />
          <Length label="Camera height" mm={height} set={setHeight} min={0} max={5000} auto={view ? `${show(view.cam[2])}` : 'Auto'} hint="Worked out from the photo. Type it if you measured it" {...L} />
          {view && !view.sure && tall && <Line n="info" t="This photo doesn’t say which lens took it, so the camera height is a guess. Type it if you know it." />}
        </div>
        <div className="sec"><b>3. Outline</b>
          <label className="f"><span>Find faint edges</span><input type="range" min={0} max={100} value={sense} aria-label="Find faint edges" onChange={e => setSense(+e.target.value)} /></label>
          <label className="f"><span>Smoothing</span><select value={detail} onChange={e => setDetail(+e.target.value)}><option value={0.1}>Fine detail</option><option value={0.2}>Normal</option><option value={0.5}>Smooth</option><option value={1}>Very smooth</option></select></label>
          <p className="mut sm">Something missing or a shadow included? Paint over it and the edge is found again.</p>
        </div>
      </div>
    </aside>

    <aside className="card right" aria-label="Tools in this photo">
      <h2>Tools found<span className="mut">{photo && !busy ? good.length : ''}</span></h2>
      <div className="scroll">{picks.map((k, i) => <div key={i} className={'found' + (k.on ? '' : ' no')} onPointerEnter={() => setHot(i)} onPointerLeave={() => setHot(-1)}>
        <input type="checkbox" checked={k.on} aria-label={`Use ${k.name}`} onChange={e => change(i, { on: e.target.checked })} />
        <span className="in"><Entry text label="Name" value={k.name} parse={t => t.length <= 60} onDone={name => change(i, { name })} /></span>
        <small className="num">{sized[i] ? `${show(sized[i]!.length)} × ${show(sized[i]!.width)}` : ''}</small>
        {k.on && <Length label="Thickness" mm={k.thick} auto={show(thick)} set={v => change(i, { thick: v })} max={150} {...L} />}
        {k.on && (k.thick || thick) > 5 && <Check label="Straight sides" on={k.straight} set={straight => change(i, { straight })} hint="For blocks and bars with square edges. The photo then also shows some of their side, and this takes it off" />}
        {k.on && k.trace.clipped && <Line n="warn" t="It lies at the edge of the photo or sheet, so check that nothing is missing" />}
      </div>)}
      {photo && !busy && !picks.length && <div className="sec"><Line n="warn" t={error || 'Nothing stood out from the background. Paint over a tool, or slide Find faint edges to the right.'} /></div>}
      {!photo && <div className="sec"><p className="mut">Every tool in the photo is listed here with its size, ready to check with calipers.</p></div>}</div>
      <div className="checks">
        {error && (photo ? picks.length > 0 : true) && <Line n="warn" t={error} />}
        {found && found.rough > 7 && <Line n="info" t="The background is busy, so check each outline closely." />}
        <button type="button" className="btn p" disabled={!good.length || !!busy} onClick={() => void take(by === 'foam' ? 'laid' : 'tray')}>{by === 'foam' ? 'Cut them where they lie' : `Add ${good.length || ''} to my tools`}</button>
        <button type="button" className="btn" disabled={!good.length || !!busy} onClick={() => void take(by === 'foam' ? 'tray' : 'laid')}>{by === 'foam' ? 'Only add them to my tools' : 'Keep this layout on the foam'}</button>
        {by !== 'foam' && <button type="button" className="btn" disabled={!good.length || !!busy} onClick={() => void take('fit')}>Keep it, and size the foam to fit</button>}
      </div>
    </aside>
  </>
}
