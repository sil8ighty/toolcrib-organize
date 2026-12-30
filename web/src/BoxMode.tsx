import { useEffect, useMemo, useState } from 'react'
import { useBuild } from './build.ts'
import { stl, threemf } from './engine/files.ts'
import { prepare, slug, tooBig } from './engine/pack.ts'
import type { Boxed, Canister, Case, Output, Rect, Shape, TipOut } from './engine/types.ts'
import { Check, Count, Entry, Icon, Length, Section } from './fields.tsx'
import { download, Line, Sheet, type Job, type Mode } from './shared.tsx'
import { ALONE, type Ghost, type Sides } from './viewport.ts'

export const shapes: [Shape, string][] = [['canister', 'Canister'], ['tipout', 'Tip-out bin'], ['case', 'Hinged case']]
const opens: Record<Shape, string> = { canister: 'Unscrew the lid', tipout: 'Tip the bucket', case: 'Open the latch, then the lid' }
/** What width, depth and height change, with the least and most of each. */
const sizes: Record<Shape, [string, number, number][]> = {
  canister: [['across', 30, 400], ['across', 30, 400], ['height', 20, 400]],
  tipout: [['width', 40, 400], ['depth', 40, 400], ['height', 40, 400]],
  case: [['width', 30, 400], ['depth', 30, 400], ['base', 20, 300]],
}

/** Boxes that close: a canister, a tip-out bin and a hinged case. */
export function BoxMode({ core, p, set, view, read, show, menu, setMenu, message, setMessage, setDims, onDim }: Mode) {
  const b = p.box, { shape } = b, L = { unit: p.unit, read }
  const [job, setJob] = useState<Job>(null), [open, setOpen] = useState(0)
  const put = (next: Partial<Boxed>, tag = '') => { setMessage(''); set({ ...p, box: { ...b, ...next } }, tag) }
  const part = <K extends 'canister' | 'tipout' | 'case'>(k: K) => <F extends keyof Boxed[K]>(f: F) => (v: Boxed[K][F]) => put({ [k]: { ...b[k], [f]: v } }, `${k}.${String(f)}`)
  const make = (d: Boxed): Output | string => { try { return core.build({ kind: 'box', ...d }) } catch (e) { return (e as Error).message } }
  const built = useMemo(() => make(b), [core, b]) // eslint-disable-line
  const out = typeof built === 'string' ? null : built, { preview, exact, error, solids } = useBuild(out, !!job)

  useEffect(() => { setJob(null); setOpen(0) }, [shape])
  useEffect(() => { if (menu) setJob(null) }, [menu])

  const size = out?.size ?? preview?.out.size ?? [0, 0, 0], reach = out?.reach ?? preview?.out.reach ?? [0, 0, 0, 0], grab = open === 0 && !!out
  const frame = () => view?.grips(grab ? reach : null, size[2], true)
  useEffect(() => { if (view && preview) { view.show(solids ?? preview.shown, preview.out.size); view.open(open); frame() } }, [view, preview, solids]) // eslint-disable-line
  useEffect(() => { view?.open(open); frame() }, [view, open]) // eslint-disable-line
  // Seen from the side it opens on, once the new shape is there.
  const seen = preview?.out.parts.map(q => q.name).join()
  useEffect(() => { view?.look('iso') }, [view, seen])
  useEffect(() => { frame(); return () => view?.grips(null) }, [view, reach.join(), size[2], grab]) // eslint-disable-line
  useEffect(() => { setDims(size.map(mm => ({ mm, edit: true }))) }, [size.join()]) // eslint-disable-line

  /** The same box with its outside this much bigger. */
  const grown = (by: [number, number, number], step = 0): Boxed => {
    const now = { ...b[shape] } as unknown as Record<string, number>
    sizes[shape].forEach(([key, least, most], k) => { if (by[k]) { const v = now[key] + by[k]; now[key] = +Math.min(most, Math.max(least, step ? Math.round(v / step) * step : v)).toFixed(3) } })
    return { ...b, [shape]: now }
  }
  const pulled = (next: Boxed, sides: Sides, done: boolean): Ghost[] => {
    const o = make(next)
    if (done) { if (typeof o === 'string') setMessage(o); else put(next); frame(); return [] }
    const s = typeof o === 'string' ? size : o.size, r = [...reach] as Rect
    for (const k of [0, 1]) if (sides[k]) r[k] = r[k + 2] - s[k]; else r[k + 2] = r[k] + s[k]
    return [{ id: ALONE, rect: r, z: 0, h: s[2], ok: typeof o !== 'string', text: (sides.some(Boolean) ? [s[0], s[1]] : [s[2]]).map(show).join(' × ') }]
  }
  const bite = p.unit === 'in' ? 25.4 / 16 : 1
  useEffect(() => {
    onDim.current = (which, mm) => {
      const by: [number, number, number] = [0, 0, 0]; by[which] = mm - size[which]
      const next = grown(by), o = make(next)
      if (typeof o === 'string') return setMessage(o)
      put(next)
      if (Math.abs(o.size[which] - mm) > 0.05) setMessage(`The nearest this can be is ${show(o.size[which])} ${p.unit}.`)
    }
    if (!view) return
    view.onPick = () => {}; view.onDrag = () => null; view.onDrop = () => {}; view.onDraw = () => []
    view.onStretch = (sides, dx, dy, done) => {
      const x = sides[0] ? -dx : sides[2] ? dx : 0, y = sides[1] ? -dy : sides[3] ? dy : 0
      return pulled(grown(shape === 'canister' ? [Math.abs(x) > Math.abs(y) ? x : y, 0, 0] : [x, y, 0], bite), sides, done)
    }
    view.onLift = (dz, done) => pulled(grown([0, 0, dz], bite), [false, false, false, false], done)
  })
  const big = useMemo(() => preview ? tooBig(preview.shown, p.printer, false, v => `${show(v)} ${p.unit}`) : [], [preview, p.printer, p.unit]) // eslint-disable-line

  const fresh = !!out && preview?.out === out
  const exportAs = async (k: '3mf' | 'step' | 'stl') => {
    if (!out || !fresh) return
    setJob({ busy: 'Building and checking' })
    const name = `toolcrib-${slug(shapes.find(s => s[0] === shape)![1])}-${size.map(v => Math.round(v)).join('x')}`, up = k.toUpperCase()
    try {
      const r = await prepare(out.parts, false)
      if (r.ok) {
        if (k === 'step') download(name + '.step', r.step, 'model/step')
        if (k === '3mf') download(name + '.3mf', threemf(r.items) as BlobPart, 'model/3mf')
        if (k === 'stl') for (const i of r.items) download(`${name}-${slug(i.name)}${i.count > 1 ? `-print-${i.count}` : ''}.stl`, stl(i.mesh) as BlobPart, 'model/stl')
      }
      setJob({ checks: r.checks, ok: r.ok, name: up })
    } catch (e) { setJob({ checks: [{ ok: false, text: (e as Error).message }], ok: false, name: up }) }
  }

  const c = b.canister, t = b.tipout, k = b.case, sc = part('canister'), st = part('tipout'), sk = part('case')
  const words = (v: Canister | TipOut | Case, where: string, s: { text: (t: string) => void; size: (mm: number) => void }) => <Section title="Text" sum={v.text || 'None'}>
    <label className="f"><span>{where}</span><span className="in"><Entry text label={where} placeholder="None" value={v.text} parse={t => t.length <= 40} onDone={t => s.text(t.trim())} /></span></label>
    <Length {...L} label="Letter height" mm={v.text_size} set={s.size} min={3} max={40} />
  </Section>

  return <>
    {typeof built === 'string' && <p className="stop" role="alert"><Icon n="warn" />{built}</p>}
    {!preview && out && <p className="stop">{error || 'Loading the geometry engine'}</p>}
    <div className="bar tools">
      <div className="seg" role="group" aria-label="Kind of box">{shapes.map(([v, n]) => <button type="button" key={v} aria-pressed={shape === v} onClick={() => put({ shape: v })}>{n}</button>)}</div>
      <label className="slide" title={opens[shape]}><span className="vh">{opens[shape]}</span><Icon n="unlid" s={16} /><input type="range" min={0} max={1} step={0.01} value={open} onChange={e => setOpen(+e.target.value)} /></label>
    </div>

    <aside className="card left" aria-label="Size">
      <h2>{shapes.find(s => s[0] === shape)![1]}</h2>
      <div className="scroll">
        {shape === 'canister' && <>
          <Section title="Size" open>
            <Length {...L} label="Diameter" mm={c.across} set={sc('across')} min={30} max={400} hint="Outside. Lids fit every canister with the same diameter, walls and thread" />
            <Length {...L} label="Height" mm={c.height} set={sc('height')} min={20} max={400} hint="Outside, with the lid on" />
            <Length {...L} label="Lid height" mm={c.lid} set={sc('lid')} max={200} auto="Auto" />
          </Section>
          <Section title="Walls" open>
            <Length {...L} label="Wall" mm={c.wall} set={sc('wall')} min={1.2} max={6} />
            <Length {...L} label="Floor and top" mm={c.floor} set={sc('floor')} min={1} max={8} />
          </Section>
        </>}
        {shape === 'tipout' && <>
          <Section title="Size" open>
            <Length {...L} label="Width" mm={t.width} set={st('width')} min={40} max={400} />
            <Length {...L} label="Depth" mm={t.depth} set={st('depth')} min={40} max={400} hint="Without the lip you pull" />
            <Length {...L} label="Height" mm={t.height} set={st('height')} min={40} max={400} hint="With the rails underneath" />
          </Section>
          <Section title="Bucket" open>
            <Count label="Tips by, degrees" value={t.tip} set={st('tip')} min={10} max={60} step={5} />
            <Count label="Compartments" value={t.cells} set={st('cells')} min={1} max={12} />
            <Length {...L} label="Wall" mm={t.wall} set={st('wall')} min={1.2} max={4} />
          </Section>
        </>}
        {shape === 'case' && <>
          <Section title="Size inside" open>
            <Length {...L} label="Width" mm={k.width} set={sk('width')} min={30} max={400} />
            <Length {...L} label="Depth" mm={k.depth} set={sk('depth')} min={30} max={400} />
            <Length {...L} label="Base height" mm={k.base} set={sk('base')} min={5} max={300} />
            <Length {...L} label="Lid height" mm={k.lid} set={sk('lid')} min={1} max={300} />
          </Section>
          <Section title="Compartments" open>
            <Count label="Across" value={k.cols} set={sk('cols')} min={1} max={12} />
            <Count label="Front to back" value={k.rows} set={sk('rows')} min={1} max={12} />
          </Section>
        </>}
      </div>
    </aside>

    <aside className="card right" aria-label="Settings">
      <h2>Details</h2>
      <div className="scroll">
        {shape === 'canister' && <>
          <Section title="Thread" open>
            <Length {...L} label="Pitch" mm={c.pitch} set={sc('pitch')} min={2.5} max={6} hint="How far one turn lifts the lid" />
            <Length {...L} label="Thread gap" mm={c.fit} set={sc('fit')} min={0.1} max={0.8} hint="Make it bigger if the lid binds on your printer" />
            <Length {...L} label="Gasket thickness" mm={c.gasket} set={sc('gasket')} max={4} auto="None" />
            <Check label="Grip grooves on the lid" on={c.grip} set={sc('grip')} />
          </Section>
          {words(c, 'Text on the lid', { text: sc('text'), size: sc('text_size') })}
        </>}
        {shape === 'tipout' && <>
          <Section title="Mounting" open>
            <Check label="Rails to stack and join" on={t.join} set={st('join')} hint="Rails underneath slide into the roof of the one below" />
            <Check label="Screw holes in the back" on={t.mount} set={st('mount')} />
          </Section>
          {words(t, 'Text on the front', { text: st('text'), size: st('text_size') })}
        </>}
        {shape === 'case' && <>
          <Section title="Hinge and latch" open>
            <label className="f"><span>M3 screws</span><select value={k.screw} onChange={e => sk('screw')(+e.target.value)}>{[20, 25, 30, 35, 40].map(v => <option key={v} value={v}>{`M3 × ${v}`}</option>)}</select></label>
            <Length {...L} label="Latch snap" mm={k.snap} set={sk('snap')} max={0.8} hint="Height of the step the latch snaps over. Lower is easier to open" />
          </Section>
          <Section title="Walls" open>
            <Length {...L} label="Wall" mm={k.wall} set={sk('wall')} min={2.4} max={6} />
            <Length {...L} label="Floor and top" mm={k.floor} set={sk('floor')} min={1.2} max={6} />
            <Length {...L} label="Corner radius" mm={k.corner} set={sk('corner')} min={1} max={40} />
          </Section>
          {words(k, 'Text on the lid', { text: sk('text'), size: sk('text_size') })}
        </>}
      </div>
      <section className="checks" aria-label="Checks" aria-live="polite">
        {message && <Line n="warn" t={message} />}
        {error && <Line n="warn" t={error} />}
        {fresh && (big.length ? big.map(t => <Line key={t} n="warn" t={t} />) : <Line n="ok" t="Fits your printer" />)}
        {out?.notes.map(n => <Line key={n.text} n={n.level} t={n.text} />)}
      </section>
    </aside>

    <footer>
      <span>Outside <b className="num">{size.map(show).join(' × ')} {p.unit}</b></span>
      <span>Plastic if solid <b className="num">{preview ? Math.round(preview.shown.reduce((v, s) => v + s.volume * s.count, 0) / 1000) : 0} cm³</b></span>
      <span className="end">{exact && 'error' in exact && exact.out === out ? 'The CAD engine couldn’t build this design' : solids && fresh ? 'Exact CAD solid' : 'Preview'}</span>
    </footer>

    {menu && <Sheet options={[['3mf', '3MF', 'For 3D printing, every part laid flat'], ['step', 'STEP', 'Solid model for CAD'], ['stl', 'STL', 'One file for each part']]} ready={fresh && !error} run={k => void exportAs(k)} job={job}
      close={() => setMenu(false)} printer={p.printer} setPrinter={(printer, t) => set({ ...p, printer }, t)} {...L} />}
  </>
}
