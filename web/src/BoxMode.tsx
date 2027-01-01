import { useContext, useEffect, useMemo, useState } from 'react'
import { useBuild } from './build.ts'
import { ColorFields, SpoolList } from './Colors.tsx'
import { painter, plain, shade, spools } from './colors.ts'
import { stl, threemf } from './engine/files.ts'
import { prepare, slicerOf, slug, tooBig, type DrawerKind } from './engine/pack.ts'
import type { Boxed, OutlineKind, Output, Rect, Shape, Texture, Zone } from './engine/types.ts'
import { Check, Count, Entry, Icon, Length, Section } from './fields.tsx'
import { FontPick, Looks, OutlinePick, TexturePick } from './looks.tsx'
import { download, Line, Sheet, type Job, type Mode } from './shared.tsx'
import { MagnetFields, WallFields } from './panels.tsx'
import { made, printing } from './state.ts'
import { ALONE, type Ghost, type Sides } from './viewport.ts'

export const shapes: [Shape, string][] = [['canister', 'Canister'], ['tipout', 'Tip-out bin'], ['case', 'Hinged case'], ['chest', 'Drawer unit']]
/** Each one as a line drawing. */
const drawn: Record<Shape, string> = {
  canister: 'M14 11v15h20v-15M12 4h24v7h-24zM17 4v7M22 4v7M27 4v7M32 4v7',
  tipout: 'M36 3h-20v24h20zM16 9l-9 4 5 14h4',
  case: 'M9 15h30v12h-30zM9 15l3-11h28l-1 11M21 15v4h6v-4',
  chest: 'M10 3h28v24h-28zM10 11h28M10 19h28M21 7h6M21 15h6M21 23h6',
}
const opens: Record<Shape, string> = { canister: 'Unscrew the lid', tipout: 'Tip the bucket', case: 'Open the latch, then the lid', chest: 'Slide the drawers' }
/** What width, depth and height change, with the least and most of each. */
const sizes: Record<Shape, [string, number, number][]> = {
  canister: [['across', 30, 400], ['depth', 30, 400], ['height', 20, 400]],
  tipout: [['width', 40, 400], ['depth', 40, 400], ['height', 40, 400]],
  case: [['width', 30, 400], ['depth', 30, 400], ['base', 20, 300]],
  chest: [['nx', 1, 9], ['ny', 1, 9], ['tall', 12, 150]],
}

/** What their sections are called, where the usual names don't suit. */
const called: Record<Shape, Partial<Record<Zone, string>>> = { case: { body: 'Base' }, tipout: { body: 'Housing', base: 'Bottom' }, chest: { body: 'Housing', base: 'Bottom' }, canister: {} }

/** Shapes each one can have. A tip-out bin is shaped as seen from the front, the others from above. */
const kinds: Record<Shape, OutlineKind[]> = {
  canister: ['round', 'hexagon', 'octagon', 'rect', 'oval', 'half', 'triangle'],
  tipout: ['rect', 'hexagon', 'octagon', 'round', 'oval'],
  case: ['rect', 'hexagon', 'half', 'octagon', 'round', 'oval'],
  chest: ['rect'],
}

/** Boxes that close: a canister, a tip-out bin, a hinged case and a unit of drawers. */
export function BoxMode({ core, p, set, view, read, show, menu, setMenu, message, setMessage, setDims, onDim }: Mode) {
  const b = p.box, { shape } = b, L = { unit: p.unit, read }
  const [job, setJob] = useState<Job>(null), [open, setOpen] = useState(0), [near, setNear] = useState(false), [side, setSide] = useState<'lid' | 'base'>('lid'), { outlines } = useContext(Looks)
  const put = (next: Partial<Boxed>, tag = '') => { setMessage(''); set({ ...p, box: { ...b, ...next } }, tag) }
  const part = <K extends Shape>(k: K) => <F extends keyof Boxed[K]>(f: F) => (v: Boxed[K][F]) => put({ [k]: { ...b[k], [f]: v } }, `${k}.${String(f)}`)
  const make = (d: Boxed): Output | string => made(core, { kind: 'box', ...d })
  const built = useMemo(() => make(b), [core, b]) // eslint-disable-line
  const out = typeof built === 'string' ? null : built, { preview, exact, error, solids } = useBuild(out, !!job)
  const known = out ?? preview?.out, filled = known ? spools(known.parts.map(q => ({ zone: q.zone, color: shade(b, q.zone) }))) : [], hues = JSON.stringify(b.colors)

  useEffect(() => { setJob(null); setOpen(0) }, [shape])
  useEffect(() => { if (menu) setJob(null) }, [menu])

  const size = out?.size ?? preview?.out.size ?? [0, 0, 0], reach = out?.reach ?? preview?.out.reach ?? [0, 0, 0, 0], grab = open === 0 && !!out
  const frame = () => view?.grips(grab ? reach : null, size[2], true)
  useEffect(() => { if (view && preview) { view.show(solids ?? preview.shown, preview.out.size, false, near ? preview.out.nest : [], painter(b)); view.open(open); frame() } }, [view, preview, solids, near, hues]) // eslint-disable-line
  useEffect(() => { view?.open(open); frame() }, [view, open]) // eslint-disable-line
  // Seen from the side it opens on, once the new shape is there.
  const seen = preview?.out.parts.map(q => q.name).join()
  useEffect(() => { view?.look('iso') }, [view, seen, near])
  useEffect(() => { frame(); return () => view?.grips(null) }, [view, reach.join(), size[2], grab]) // eslint-disable-line
  useEffect(() => { setDims(size.map(mm => ({ mm, edit: true }))) }, [size.join()]) // eslint-disable-line

  // The second size that makes the outline: seen from the front it's the height.
  const own = b[shape], look = 'outline' in own ? own.outline : 'rect', round = look === 'round', other = shape === 'tipout' ? 2 : 1
  const axes = sizes[shape].map((a, i) => round && i === other ? sizes[shape][0] : a)
  /** Regular proportions for a shape, going by the outside, with walls added to what is kept. */
  const evened = (kind: OutlineKind): Partial<typeof own> => {
    const ratio = outlines.find(o => o.id === kind)?.ratio ?? 1, now = own as unknown as Record<string, number>, [[a, lo, hi], one] = sizes[shape]
    const [c, low, high] = shape === 'canister' ? ['depth', 30, 400] as const : shape === 'case' ? one : sizes.tipout[2], more = shape === 'case' ? 2 * b.case.wall : 0
    const w = Math.min(hi, Math.max(lo, (low + more) / ratio - more, now[a])), d = Math.min(high, (w + more) * ratio - more)
    return { [a]: +w.toFixed(2), [c]: +d.toFixed(2) }
  }
  const outline = (kind: OutlineKind) => put({ [shape]: { ...own, ...(kind === 'rect' ? {} : evened(kind)), outline: kind } })
  const across2 = own as unknown as Record<string, number>, even = evened(look) as Record<string, number>
  const uneven = ['hexagon', 'octagon', 'half', 'triangle'].includes(look) && Object.keys(even).some(k => Math.abs(even[k] - across2[k]) > 0.05)

  /** The same box with its outside this much bigger. */
  const grown = (by: [number, number, number], step = 0): Boxed => {
    const now = { ...b[shape] } as unknown as Record<string, number>
    axes.forEach(([key, least, most], k) => { if (by[k]) { const v = now[key] + by[k]; now[key] = +Math.min(most, Math.max(least, step ? Math.round(v / step) * step : v)).toFixed(3) } })
    if (shape === 'chest') { now.nx = b.chest.nx; now.ny = b.chest.ny; now.tall = b.chest.tall; [['nx', 0], ['ny', 1]].forEach(([k, i]) => { now[k] = Math.min(9, Math.max(1, Math.round(now[k] + by[i as 0 | 1] / 42))) }); now.tall = +Math.min(150, Math.max(12, now.tall + by[2] / b.chest.drawers)).toFixed(3) }
    if (round) now[sizes[shape][other][0]] = now[sizes[shape][0][0]]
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
      return pulled(grown(round && shape !== 'tipout' ? [Math.abs(x) > Math.abs(y) ? x : y, 0, 0] : [x, y, 0], bite), sides, done)
    }
    view.onLift = (dz, done) => pulled(grown([0, 0, dz], bite), [false, false, false, false], done)
  })
  const big = useMemo(() => preview ? tooBig(preview.shown, p.printer, false, v => `${show(v)} ${p.unit}`) : [], [preview, p.printer, p.unit]) // eslint-disable-line

  const fresh = !!out && preview?.out === out
  const exportAs = async (k: DrawerKind) => {
    if (!out || !fresh) return
    setJob({ busy: 'Building and checking' })
    const name = `toolcrib-${slug(shapes.find(s => s[0] === shape)![1])}-${size.map(v => Math.round(v)).join('x')}`, up = k === 'prusa' ? '3MF' : k.toUpperCase()
    try {
      const r = await prepare(k === 'stl' ? (make(plain(b)) as Output).parts : out.parts, false)
      if (r.ok) {
        if (k === 'step') download(name + '.step', r.step, 'model/step')
        if (k === '3mf' || k === 'prusa') download(name + (k === 'prusa' ? '-prusaslicer.3mf' : '.3mf'), threemf(r.items.map(i => ({ ...i, color: shade(b, i.zone ?? 'body') })), slicerOf(k), filled.map(s => s.hex)) as BlobPart, 'model/3mf')
        if (k === 'stl') for (const i of r.items) download(`${name}-${slug(i.name)}${i.count > 1 ? `-print-${i.count}` : ''}.stl`, stl(i.mesh) as BlobPart, 'model/stl')
      }
      setJob({ checks: r.checks, ok: r.ok, name: up })
    } catch (e) { setJob({ checks: [{ ok: false, text: (e as Error).message }], ok: false, name: up }) }
  }

  const c = b.canister, t = b.tipout, k = b.case, u = b.chest, su = part('chest'), sc = part('canister'), st = part('tipout'), sk = part('case')
  const [first] = sizes[shape][0], wide = (v: number) => put({ [shape]: { ...own, [first]: v, ...(round ? { [sizes[shape][other][0]]: v } : {}) } }, `${shape}.${first}`)
  const mine = <F extends string>(f: F, v: unknown, tag = f as string) => put({ [shape]: { ...own, [f]: v } }, `${shape}.${tag}`)
  const line = (where: string, f: 'text' | 'side', text: string, size: number) => <>
    <label className="f"><span>{where}</span><span className="in"><Entry text label={where} placeholder="None" value={text} parse={t => t.length <= 40} onDone={t => mine(f, t.trim())} /></span></label>
    {text && <Length {...L} label="Letter height" mm={size} set={v => mine(f + '_size', v)} min={3} max={60} />}
  </>
  const words = <Section title="Text" open sum={['text' in own ? own.text : '', 'side' in own ? own.side : ''].filter(Boolean).join(', ') || 'None'}>
    {'text' in own && line(shape === 'tipout' ? 'On the front' : 'On the lid', 'text', own.text, own.text_size)}
    {'side' in own && line('On the front', 'side', own.side, own.side_size)}
    <FontPick value={own.font} set={id => mine('font', id)} />
  </Section>
  // What the lid has when it isn't the same as the base. Older canisters could only leave it plain.
  const lidded = shape === 'canister' ? c : shape === 'case' ? k : null, below = shape === 'canister' ? 'Body' : 'Base', gripped = shape === 'canister' && round && c.grip
  const lid: Texture | null = !lidded ? null : lidded.lid_look ?? (shape === 'canister' && !c.lid_texture ? { ...own.texture, kind: 'none' } : null)
  const dressLid = (t: Texture | null, tag = 'lid_look') => put({ [shape]: { ...own, lid_look: t, ...(shape === 'canister' ? { lid_texture: true } : {}) } }, `${shape}.${tag}`)
  const onLid = !!lid && !gripped && side === 'lid'
  const surface = <Section title="Texture" open sum={own.texture.kind === 'none' && (lid ?? own.texture).kind === 'none' ? 'None' : 'On'}>
    {shape === 'canister' && round && <Check label="Grip grooves around the lid" on={c.grip} set={sc('grip')} />}
    {lidded && !gripped && <>
      <div className="seg" role="group" aria-label={`Texture of the lid and ${below.toLowerCase()}`}>
        <button type="button" aria-pressed={!lid} onClick={() => { if (lid) dressLid(null) }}>Matching lid</button>
        <button type="button" aria-pressed={!!lid} onClick={() => { if (!lid) { dressLid({ ...own.texture }); setSide('lid') } }}>Separate lid</button>
      </div>
      {lid && <div className="seg" role="group" aria-label="Part to change">
        {(['lid', 'base'] as const).map(v => <button type="button" key={v} aria-pressed={side === v} onClick={() => setSide(v)}>{v === 'lid' ? 'Lid' : below}</button>)}
      </div>}
    </>}
    {onLid
      ? <TexturePick key="lid" {...L} value={lid!} set={(t, tag) => dressLid(t, tag && `lid.${tag}`)} />
      : <TexturePick key="base" {...L} value={own.texture} set={(t, tag) => mine('texture', t, tag)} />}
  </Section>
  const form = <Section title={shape === 'tipout' ? 'Shape, from the front' : 'Shape'} open sum={outlines.find(o => o.id === look)?.name}>
    <OutlinePick value={look} kinds={kinds[shape]} set={outline} />
    {uneven && <button type="button" className="btn" title="Makes it a regular shape" onClick={() => put({ [shape]: { ...own, ...even } })}>Make all sides even</button>}
    {'corner' in own && !['round', 'oval'].includes(look) && (shape !== 'tipout' || look !== 'rect') && <Length {...L} label="Corner radius" mm={own.corner} set={v => mine('corner', v)} min={1} max={40} />}
  </Section>

  return <>
    {typeof built === 'string' && <p className="stop" role="alert"><Icon n="warn" />{built}</p>}
    {!preview && out && <p className="stop">{error || 'Loading the geometry engine'}</p>}
    <div className="bar tools">
      <label className="slide" title={opens[shape]}><span className="vh">{opens[shape]}</span><Icon n="unlid" s={16} /><input type="range" min={0} max={1} step={0.01} value={open} onChange={e => setOpen(+e.target.value)} /></label>
      {!!out?.nest?.length && <button type="button" className="btn" aria-pressed={near} title="See how several fit together. Only one is exported" onClick={() => setNear(!near)}>Neighbors</button>}
    </div>

    <aside className="card left" aria-label="Size">
      <h2>{shapes.find(s => s[0] === shape)![1]}</h2>
      <div className="scroll">
        <div className="sec"><div className="tiles" role="group" aria-label="Kind of box">{shapes.map(([v, n]) => <button type="button" className="line" key={v} aria-pressed={shape === v} onClick={() => put({ shape: v })}><svg viewBox="0 0 48 30"><path d={drawn[v]} /></svg><span>{n}</span></button>)}</div></div>
        {shape !== 'chest' && form}
        {shape === 'canister' && <>
          <Section title="Size" open>
            <Length {...L} label={round ? 'Diameter' : 'Width'} mm={c.across} set={wide} min={30} max={400} hint="Outside. Lids fit every canister with the same shape, size, walls and thread" />
            {!round && <Length {...L} label="Depth" mm={c.depth} set={sc('depth')} min={30} max={400} hint="Outside" />}
            <Length {...L} label="Height" mm={c.height} set={sc('height')} min={20} max={400} hint="Outside, with the lid on" />
            <Length {...L} label="Lid height" mm={c.lid} set={sc('lid')} max={200} auto="Auto" />
          </Section>
          <Section title="Walls" open>
            <Length {...L} label="Wall" mm={c.wall} set={sc('wall')} min={1.2} max={6} />
            <Length {...L} label="Floor and top" mm={c.floor} set={sc('floor')} min={1} max={8} />
          </Section>
          <Section title="Magnets" open><MagnetFields value={c} set={(v, t) => put({ canister: v }, `canister.${t}`)} {...L} /></Section>
        </>}
        {shape === 'tipout' && <>
          <Section title="Size" open>
            <Length {...L} label={round ? 'Diameter' : 'Width'} mm={t.width} set={wide} min={40} max={400} />
            <Length {...L} label="Depth" mm={t.depth} set={st('depth')} min={40} max={400} hint="Without the lip you pull" />
            {!round && <Length {...L} label="Height" mm={t.height} set={st('height')} min={40} max={400} hint={t.outline === 'rect' ? 'With the rails underneath' : 'Outside'} />}
          </Section>
          <Section title="Bucket" open>
            <Count label="Tips by, degrees" value={t.tip} set={st('tip')} min={10} max={60} step={5} />
            <Count label="Compartments" value={t.cells} set={st('cells')} min={1} max={12} />
            <Length {...L} label="Wall" mm={t.wall} set={st('wall')} min={1.2} max={4} />
          </Section>
        </>}
        {shape === 'case' && <>
          <Section title="Size inside" open>
            <Length {...L} label={round ? 'Diameter' : 'Width'} mm={k.width} set={wide} min={30} max={400} />
            {!round && <Length {...L} label="Depth" mm={k.depth} set={sk('depth')} min={30} max={400} />}
            <Length {...L} label="Base height" mm={k.base} set={sk('base')} min={5} max={300} />
            <Length {...L} label="Lid height" mm={k.lid} set={sk('lid')} min={1} max={300} />
          </Section>
          <Section title="Compartments" open>
            <Count label="Across" value={k.cols} set={sk('cols')} min={1} max={12} />
            <Count label="Front to back" value={k.rows} set={sk('rows')} min={1} max={12} />
          </Section>
        </>}
        {shape === 'chest' && <>
          <Section title="Size" open>
            <Count label="Width, cells" value={u.nx} set={su('nx')} min={1} max={9} />
            <Count label="Depth, cells" value={u.ny} set={su('ny')} min={1} max={9} />
          </Section>
          <Section title="Drawers" open>
            <Count label="How many" value={u.drawers} set={su('drawers')} min={1} max={10} />
            <Length {...L} label="Height of each" mm={u.tall} set={su('tall')} min={12} max={150} />
            <Count label="Compartments across" value={u.cols} set={su('cols')} min={1} max={12} />
            <Count label="Front to back" value={u.rows} set={su('rows')} min={1} max={12} />
          </Section>
          <Section title="Labels, from the top" open>
            <div className="labels">{Array.from({ length: u.drawers }, (_, i) => <span className="in" key={i}><small>{i + 1}</small><Entry text label={`Label on drawer ${i + 1}`} placeholder="Label" value={u.labels[i] ?? ''} parse={t => t.length <= 40} onDone={t => su('labels')(Array.from({ length: u.drawers }, (_, k) => k === i ? t.trim() : u.labels[k] ?? ''))} /></span>)}</div>
            <Length {...L} label="Letter height" mm={u.text_size} set={su('text_size')} min={3} max={40} hint="Cut into the front. It shrinks to fit" />
            <FontPick value={u.font} set={su('font')} />
          </Section>
        </>}
      </div>
    </aside>

    <aside className="card right" aria-label="Settings">
      <h2>Details</h2>
      <div className="scroll">
        {known && <ColorFields key={'hues' + shape} value={b} zones={known.zones} usual={shape === 'chest' && u.feet && u.hang === 'none' ? 4.75 : 3} spools={filled} {...L} called={called[shape]} set={(v, t) => put({ colors: v.colors, base_h: v.base_h }, t)} />}
        {surface}
        {shape !== 'chest' && words}
        {shape === 'canister' && <>
          <Section title="Thread" open>
            <Length {...L} label="Pitch" mm={c.pitch} set={sc('pitch')} min={2.5} max={6} hint="How far one turn lifts the lid" />
            <Length {...L} label="Thread gap" mm={c.fit} set={sc('fit')} min={0.1} max={0.8} hint="Make it bigger if the lid binds on your printer" />
            <Length {...L} label="Gasket thickness" mm={c.gasket} set={sc('gasket')} max={4} auto="None" />
          </Section>
        </>}
        {shape === 'chest' && <WallFields value={u} set={(v, t) => put({ chest: v }, `chest.${t ?? 'hang'}`)} {...L} />}
        {shape === 'chest' && <Section title="Stacking and walls" open>
          <Check label="Lip on top" on={u.lip} set={su('lip')} hint="A Gridfinity bin or tray of the same size stacks on it" />
          {u.hang === 'none' && <Check label="Gridfinity feet" on={u.feet} set={su('feet')} hint="Without them the housing prints on its back" />}
          {u.hang === 'none' && <MagnetFields value={u} set={(v, t) => put({ chest: v }, `chest.${t}`)} {...L} feet={u.feet} label={u.feet ? 'Magnet pockets in the feet' : undefined} />}
          <Length {...L} label="Wall" mm={u.wall} set={su('wall')} min={1.6} max={5} />
        </Section>}
        {shape === 'tipout' && <>
          <Section title="Mounting" open>
            {t.outline === 'rect' && <Check label="Rails to stack and join" on={t.join} set={st('join')} hint="Rails underneath slide into the roof of the one below" />}
            <Check label="Screw holes in the back" on={t.mount} set={st('mount')} />
            <MagnetFields value={t} set={(v, x) => put({ tipout: v }, `tipout.${x}`)} {...L} label="Magnet pockets in the back" />
          </Section>
        </>}
        {shape === 'case' && <>
          <Section title="Hinge and latch" open>
            <label className="f"><span>M3 screws</span><select value={k.screw} onChange={e => sk('screw')(+e.target.value)}>{[20, 25, 30, 35, 40].map(v => <option key={v} value={v}>{`M3 × ${v}`}</option>)}</select></label>
            <Length {...L} label="Latch snap" mm={k.snap} set={sk('snap')} max={0.8} hint="Height of the step the latch snaps over. Lower is easier to open" />
          </Section>
          <Section title="Walls" open>
            <Length {...L} label="Wall" mm={k.wall} set={sk('wall')} min={2.4} max={6} />
            <Length {...L} label="Floor and top" mm={k.floor} set={sk('floor')} min={1.2} max={6} />
          </Section>
          <Section title="Magnets" open><MagnetFields value={k} set={(v, t) => put({ case: v }, `case.${t}`)} {...L} /></Section>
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

    {menu && <Sheet options={[['3mf', '3MF', 'Bambu Studio and OrcaSlicer, with colors'], ['prusa', '3MF', 'PrusaSlicer, with colors'], ['step', 'STEP', 'Solid model for CAD'], ['stl', 'STL', 'One file for each part, in one color']]} ready={fresh && !error} run={k => void exportAs(k)} job={job}
      close={() => setMenu(false)} printer={p.printer} setPrinter={(printer, t) => set(printing(p, printer), t)} {...L}><SpoolList spools={filled} called={called[shape]} /></Sheet>}
  </>
}
