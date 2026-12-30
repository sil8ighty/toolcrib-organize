import { useState } from 'react'
import type { Base, Bin, EdgeStyle, Label, P4, Rack, Rim } from './engine/types.ts'
import { Check, Color, Count, Entry, Length, Pick, Section, type Read } from './fields.tsx'
import { count, cutters, fmt, joined, rebase, type RackKind, type Unit } from './state.ts'

interface P<T> { value: T; set: (v: T, tag?: string) => void; unit: Unit; read: Read }

function BaseFields({ value: b, set, unit, read, bin }: P<Base> & { bin?: boolean }) {
  const s = <K extends keyof Base>(k: K) => (v: Base[K]) => set({ ...b, [k]: v }, 'base.' + k), g = b.kind === 'grid', L = { unit, read }
  return <>
    <Pick label="Underside" value={b.kind} set={s('kind')} options={[['grid', 'Gridfinity feet'], ['flat', 'Flat']]} />
    {g && <>
      <Check label="Half-size feet" on={b.half} set={s('half')} hint="Lets the part sit on half steps of the grid" />
      {bin && <Check label="Light feet" on={b.light} set={s('light')} hint="Hollow feet that save plastic" />}
      <Check label="Magnet holes" on={b.magnets} set={s('magnets')} />
      {b.magnets && <><Length {...L} label="Magnet hole" mm={b.magnet_d} set={s('magnet_d')} min={2} max={10} /><Length {...L} label="Magnet depth" mm={b.magnet_h} set={s('magnet_h')} min={0.5} max={4} /></>}
      <Check label="Screw holes" on={b.screws} set={s('screws')} />
      {b.screws && <Length {...L} label="Screw hole" mm={b.screw_d} set={s('screw_d')} min={1.5} max={5} />}
      <Length {...L} label="Grid size" mm={b.pitch} set={s('pitch')} min={30} max={100} hint="Standard Gridfinity is 42 mm" />
      <Length {...L} label="Gap between bins" mm={b.clearance} set={s('clearance')} min={0} max={2} />
    </>}
  </>
}

const styles: [Label, string][] = [['raised', 'Raised'], ['top', 'Raised, 2-color'], ['inlay', 'Flush, 2-color'], ['engraved', 'Engraved']]
const finishes: [EdgeStyle, string][] = [['sharp', 'Square'], ['chamfer', 'Chamfer'], ['round', 'Fillet']]

function Edges<T extends { edge: EdgeStyle; edge_size: number }>({ value: v, set, unit, read, hint }: P<T> & { hint: string }) {
  return <Section title="Edges" open sum={v.edge === 'sharp' ? 'Square' : `${v.edge === 'round' ? 'Fillet' : 'Chamfer'} ${fmt(v.edge_size, unit)} ${unit}`}>
    <Pick label="Finish" value={v.edge} set={e => set({ ...v, edge: e }, 'edge')} options={finishes} />
    {v.edge !== 'sharp' && <Length unit={unit} read={read} label={v.edge === 'round' ? 'Fillet radius' : 'Chamfer size'} mm={v.edge_size} set={e => set({ ...v, edge_size: e }, 'edge_size')} min={0.2} max={3} hint={hint} />}
  </Section>
}

function RimFields<T extends Rim>({ value: v, set, unit, read }: P<T>) {
  return <>
    <Check label="Rim in its own color" on={v.rim_on} set={on => set({ ...v, rim_on: on })} hint="Prints the top edge in another filament, with one change" />
    {v.rim_on && <>
      <Color label="Color" value={v.rim_color} set={c => set({ ...v, rim_color: c }, 'rim_color')} />
      <Length unit={unit} read={read} label="Color depth" mm={v.rim_h} set={h => set({ ...v, rim_h: h }, 'rim_h')} min={0.4} max={200} hint="How far down from the top the color goes" />
    </>}
  </>
}

const shares = (t: string) => { const v = t.split(/[,:\s]+/).filter(Boolean).map(Number); return v.length && v.length <= 24 && v.every(x => x > 0 && Number.isFinite(x)) ? v : null }

/** A plan of the compartments, seen from above. Pick two to join everything between them. */
function Joins({ value: b, set }: { value: Bin; set: (m: P4[]) => void }) {
  const [first, setFirst] = useState<P4 | null>(null), [nx, ny] = [b.cols.length, b.rows.length], list = joined(b)
  const same = (a: P4, c: P4) => a.every((v, k) => v === c[k])
  const all: P4[] = []
  for (let j = ny - 1; j >= 0; j--) for (let i = 0; i < nx; i++) { const m = list.find(m => m[0] <= i && i <= m[2] && m[1] <= j && j <= m[3]) ?? [i, j, i, j]; if (m[0] === i && m[3] === j) all.push(m) }
  const click = (m: P4) => {
    if (!first) return setFirst(m)
    setFirst(null)
    if (same(first, m)) return set(list.filter(o => !same(o, m)))
    // The new one takes in whatever it would cut through.
    let r: P4 = [...first], rest = list
    const take = (o: P4) => { r = [Math.min(r[0], o[0]), Math.min(r[1], o[1]), Math.max(r[2], o[2]), Math.max(r[3], o[3])] }
    take(m)
    for (;;) { const hit = rest.find(o => !(r[2] < o[0] || o[2] < r[0] || r[3] < o[1] || o[3] < r[1])); if (!hit) break; take(hit); rest = rest.filter(o => o !== hit) }
    set([...rest, r])
  }
  const live = first && all.some(m => same(m, first)) ? first : null
  return <div className="stack"><span className="mut sm">{live ? list.some(m => same(m, live)) ? 'Pick it again to split it, or another to join' : 'Now pick another to join it with' : 'Join compartments: pick two'}</span>
    <div className="joins" role="group" aria-label="Compartments, seen from above" style={{ gridTemplateColumns: b.cols.map(c => `${c}fr`).join(' '), gridTemplateRows: `repeat(${ny}, 26px)` }}>
      {all.map(m => { const n = (ny - 1 - m[3]) * nx + m[0] + 1; return <button type="button" key={n} aria-label={`Compartment ${n}`} aria-pressed={!!live && same(live, m)} style={{ gridColumn: `${m[0] + 1} / ${m[2] + 2}`, gridRow: `${ny - m[3]} / ${ny - m[1] + 1}` }} onClick={() => click(m)}>{n}</button> })}</div></div>
}

export function BinInside({ value: b, set, unit, read }: P<Bin>) {
  const s = <K extends keyof Bin>(k: K) => (v: Bin[K]) => set({ ...b, [k]: v }, k), L = { unit, read }
  const n = b.cols.length * b.rows.length, joins = b.removable && b.cols.length > 1 ? [] : joined(b)
  /** Whether this one is part of a bigger compartment that has its own label. */
  const inside = (i: number) => { const x = i % b.cols.length, y = b.rows.length - 1 - Math.floor(i / b.cols.length); return joins.some(m => m[0] <= x && x <= m[2] && m[1] <= y && y <= m[3] && (m[0] !== x || m[3] !== y)) }
  const even = (k: 'cols' | 'rows') => (c: number) => set({ ...b, [k]: Array(c).fill(1) }, k)
  return <>
    <Section title="Compartments" open sum={`${b.cols.length} × ${b.rows.length}`}>
      <Count label="Across" value={b.cols.length} set={even('cols')} min={1} max={24} />
      <Count label="Front to back" value={b.rows.length} set={even('rows')} min={1} max={24} />
      {b.cols.length > 1 && <label className="f" title="Relative widths, left to right. 1, 1, 2 makes the last one twice as wide"><span>Widths</span><span className="in"><Entry text label="Relative widths" value={b.cols.join(', ')} parse={shares} onDone={t => s('cols')(shares(t)!)} /></span></label>}
      {b.rows.length > 1 && <label className="f" title="Relative depths, front to back"><span>Depths</span><span className="in"><Entry text label="Relative depths" value={b.rows.join(', ')} parse={shares} onDone={t => s('rows')(shares(t)!)} /></span></label>}
      {b.cols.length * b.rows.length > 1 && <><Length {...L} label="Divider thickness" mm={b.divider} set={s('divider')} min={0.8} max={5} /><Length {...L} label="Lower dividers by" mm={b.divider_drop} set={s('divider_drop')} max={200} /></>}
      {n > 1 && n <= 60 && !(b.removable && b.cols.length > 1) && <Joins value={b} set={m => set({ ...b, merge: m })} />}
      {b.cols.length > 1 && <Check label="Slide-in dividers" on={b.removable} set={s('removable')} hint="Prints the left-to-right dividers as separate plates" />}
      {b.cols.length > 1 && b.removable && <Length {...L} label="Divider fit" mm={b.divider_fit} set={s('divider_fit')} max={1} hint="Extra room in the guides" />}
    </Section>
    <Section title="Movable plates" open={b.slots} sum={b.slots ? 'On' : 'Off'}>
      <Check label="Slotted lanes" on={b.slots} set={s('slots')} hint="Lanes from front to back for drills, taps and end mills. Labeled plates divide them and can be moved" />
      {b.slots && <>
        <Length {...L} label="Slot every" mm={b.slot_step} set={s('slot_step')} min={6} max={200} />
        <Check label="Round lane floors" on={b.cradle} set={s('cradle')} hint="Tools roll to the middle" />
        <Length {...L} label="Plate fit" mm={b.plate_fit} set={s('plate_fit')} max={0.5} hint="Gap on each side of a plate" />
        <Length {...L} label="Label height" mm={b.label_size} set={s('label_size')} min={3} max={20} />
        <p className="mut sm">Plates in each lane, front to back, with commas between them. Commas alone make blank plates.</p>
        <div className="labels">{b.cols.map((_, i) => <span className="in" key={i}><small>{i + 1}</small><Entry text label={`Plates in lane ${i + 1}`} placeholder="1/4, 5/16, 3/8" value={b.plates[i] ?? ''} parse={t => t.length <= 400} onDone={t => s('plates')(b.cols.map((_, k) => k === i ? t.trim() : b.plates[k] ?? ''))} /></span>)}</div>
      </>}
    </Section>
    {!b.slots && <Section title="Scoop and floor" open sum={b.scoop ? 'Scoop' : 'No scoop'}>
      <Check label="Finger scoop" on={b.scoop} set={s('scoop')} />
      {b.scoop && <><Length {...L} label="Scoop radius" mm={b.scoop_r} set={s('scoop_r')} max={100} auto="Auto" hint="Leave empty to size it for the bin" /><Check label="Level with the lip" on={b.scoop_flush} set={s('scoop_flush')} hint="Stops small parts catching under the front lip" /></>}
      <Count label="Floor slope, degrees" value={b.slope} set={s('slope')} min={0} max={45} />
      <Length {...L} label="Floor rounding" mm={b.fillet} set={s('fillet')} max={10} />
    </Section>}
    {!b.slots && <Section title="Label tab" open sum={b.tab === 'none' ? 'Off' : 'On'}>
      <Pick label="Tab" value={b.tab} set={s('tab')} options={[['none', 'None'], ['full', 'Full width'], ['left', 'Left'], ['center', 'Center'], ['right', 'Right']]} />
      {b.tab !== 'none' && <>
        <Length {...L} label="Tab depth" mm={b.tab_depth} set={s('tab_depth')} min={5} max={40} />
        {b.tab !== 'full' && <Length {...L} label="Tab width" mm={b.tab_width} set={s('tab_width')} min={8} max={300} />}
        <Count label="Underside, degrees" value={b.tab_angle} set={s('tab_angle')} min={30} max={70} step={5} />
        <Pick label="Text" value={b.label_style === 'none' ? 'raised' : b.label_style} set={s('label_style')} options={styles} />
        <Length {...L} label="Text height" mm={b.label_size} set={s('label_size')} min={3} max={20} />
        <div className="labels">{Array.from({ length: Math.min(n, 60) }, (_, i) => i).filter(i => !inside(i)).map(i => <span className="in" key={i}><small>{i + 1}</small><Entry text label={`Label ${i + 1}`} placeholder="Label" value={b.labels[i] ?? ''} parse={t => t.length <= 40} onDone={t => { const l = Array.from({ length: n }, (_, k) => b.labels[k] ?? ''); l[i] = t.trim(); s('labels')(l) }} /></span>)}</div>
      </>}
    </Section>}
  </>
}

export function BinHeight({ value: b, set, unit, read }: P<Bin>) {
  return <>
    {b.custom_height ? <Length unit={unit} read={read} label="Height" mm={b.height} set={h => set({ ...b, height: h }, 'height')} min={8} max={500} /> : <Count label={`Height, ${fmt(7, unit)} ${unit} units`} value={b.units} set={n => set({ ...b, units: n }, 'units')} min={1} max={60} />}
    <Check label="Exact height" on={b.custom_height} set={on => set({ ...b, custom_height: on, height: on ? b.units * 7 : b.height }, 'custom_height')} />
  </>
}

/** `whole` keeps to whole cells, as a drawer does. `sized` leaves the size to someone else. */
/** Ready-made starting points. Each keeps the feet's own settings. */
const starts: [string, string, (b: Bin) => Partial<Bin>][] = [
  ['open', 'Open-front stacking bin', b => ({ base: { ...b.base, kind: 'grid' }, nx: 2, ny: 3, units: 9, custom_height: false, lip: 'stack', open_front: true, card: true, card_text: 'M4 BOLTS' })],
  ['slots', 'Slotted tray for cutters', b => ({ base: { ...b.base, kind: 'grid' }, nx: 3, ny: 5, units: 5, custom_height: false, lip: 'none', slots: true, cradle: true, cols: [1, 1, 1], plates: ['1/8, 3/16, 1/4', '5/16, 3/8', '1/2, 5/8'] })],
  ['tray', 'Desk or drawer tray', b => ({ base: { ...b.base, kind: 'flat' }, width: 200, depth: 70, custom_height: true, height: 25, wall: 2, lip: 'none', grip: true })],
  ['cup', 'Pen and tool cup', b => ({ base: { ...b.base, kind: 'flat' }, width: 80, depth: 80, custom_height: true, height: 105, wall: 2, lip: 'none', grip: true })],
  ['grid', 'Gridfinity bin', b => ({ base: { ...b.base, kind: 'grid' }, nx: 2, ny: 1, units: 6, custom_height: false, lip: 'stack', tab: 'full', scoop: true })],
]
const plainBin: Partial<Bin> = { cols: [1], rows: [1], merge: [], labels: [], front: '', tab: 'none', scoop: false, slope: 0, open_front: false, front_h: 0, front_run: 0, card: false, card_text: '', grip: false, slots: false, plates: [], vents: false, removable: false, divider_drop: 0, cutouts: [false, false, false, false], lid: 'none', wall: 1.2 }
const Starts = ({ value: b, set }: { value: Bin; set: (b: Bin) => void }) =>
  <div className="sec"><label className="f"><span>Start from</span><select value="" onChange={e => { const s = starts.find(s => s[0] === e.target.value); if (s) set({ ...b, ...plainBin, ...s[2](b), base: { ...s[2](b).base!, over: [0, 0, 0, 0] } }) }}><option value="">Choose</option>{starts.map(([k, n]) => <option key={k} value={k}>{n}</option>)}</select></label></div>

export function BinOutside({ value: b, set, unit, read, whole, sized }: P<Bin> & { whole?: boolean; sized?: boolean }) {
  const s = <K extends keyof Bin>(k: K) => (v: Bin[K]) => set({ ...b, [k]: v }, k), L = { unit, read }, g = b.base.kind === 'grid'
  const side = ['Front', 'Back', 'Left', 'Right'], least = whole && !b.base.half ? 1 : 0.5
  return <>
    {!sized && !whole && <Starts value={b} set={v => set(v)} />}
    {!sized && <Section title="Size" open>
      {g ? <><Count label="Width, cells" value={b.nx} set={s('nx')} min={least} max={20} step={least} /><Count label="Depth, cells" value={b.ny} set={s('ny')} min={least} max={20} step={least} /></>
        : <><Length {...L} label="Width" mm={b.width} set={s('width')} min={15} /><Length {...L} label="Depth" mm={b.depth} set={s('depth')} min={15} /></>}
      <BinHeight value={b} set={set} {...L} />
    </Section>}
    <Section title="Base" sum={(g ? 'Gridfinity feet' : 'Flat') + (b.base.magnets ? ', magnets' : '')}><BaseFields bin value={b.base} set={(v, t) => set(rebase(b, v), t)} unit={unit} read={read} /></Section>
    <Section title="Walls" sum={`${fmt(b.wall, unit)} ${unit}`}>
      <Length {...L} label="Wall thickness" mm={b.wall} set={s('wall')} min={0.4} max={2.6} />
      <Length {...L} label="Floor thickness" mm={b.floor} set={s('floor')} min={0.4} max={20} />
      <Length {...L} label="Inside corners" mm={b.corner} set={s('corner')} min={0.3} max={3.75} hint="Corner radius" />
      <Check label="Hexagon vents" on={b.vents} set={s('vents')} hint="Openings in the walls that save plastic" />
      <Check label="Grip grooves" on={b.grip} set={s('grip')} hint="Upright grooves around the outside. They need walls 1.2 mm or thicker" />
      {b.vents && <Length {...L} label="Vent size" mm={b.vent_size} set={s('vent_size')} min={3} max={30} />}
    </Section>
    <Section title="Open front" open={b.open_front} sum={b.open_front ? b.card ? 'With a label card' : 'On' : 'Off'}>
      <Check label="Low front, sloped sides" on={b.open_front} set={s('open_front')} hint="Reach in while another bin sits on top" />
      {b.open_front && <>
        <Length {...L} label="Front height" mm={b.front_h} set={s('front_h')} max={300} auto="Auto" />
        <Length {...L} label="Opening depth" mm={b.front_run} set={s('front_run')} max={500} auto="Auto" hint="How far back the sides reach full height" />
        <Check label="Slide-in label card" on={b.card} set={s('card')} hint="Prints as its own flat part, so you can change it later" />
        {b.card && <label className="f"><span>Card text</span><span className="in"><Entry text label="Card text" value={b.card_text} placeholder="Blank" parse={t => t.length <= 40} onDone={t => s('card_text')(t.trim())} /></span></label>}
      </>}
    </Section>
    <Section title="Front text" sum={b.front.trim() || 'None'}>
      <label className="f"><span>Text</span><span className="in"><Entry text label="Front text" value={b.front} placeholder="None" parse={t => t.length <= 40} onDone={t => s('front')(t.trim())} /></span></label>
      <Length {...L} label="Text height" mm={b.front_size} set={s('front_size')} min={3} max={60} hint="Cut into the front wall. It shrinks to fit" />
    </Section>
    <Edges value={b} set={set} {...L} hint="Thin walls take as much of it as they safely can. The stacking lip keeps its standard shape" />
    <Section title="Finger cutouts" sum={b.cutouts.some(Boolean) ? side.filter((_, i) => b.cutouts[i]).join(', ') : 'None'}>
      <div className="two">{side.map((n, i) => <Check key={n} label={n} on={b.cutouts[i]} set={on => s('cutouts')(b.cutouts.map((c, k) => k === i ? on : c) as Bin['cutouts'])} />)}</div>
      <Count label="Share of wall, %" value={Math.round(b.cutout_width * 100)} set={v => s('cutout_width')(v / 100)} min={10} max={90} step={5} />
      <Length {...L} label="Cutout depth" mm={b.cutout_depth} set={s('cutout_depth')} min={3} max={200} />
    </Section>
    <Section title="Rim and lid" open sum={(b.lip === 'stack' ? 'Stackable' : 'Plain') + (b.rim_on ? ', colored' : '') + (b.lid === 'none' ? '' : ', lid')}>
      <RimFields value={b} set={set} {...L} />
      <Pick label="Shape" value={b.lip} set={s('lip')} options={[['stack', 'Stacking lip'], ['none', 'Plain']]} />
      <Pick label="Lid" value={b.lid} set={s('lid')} options={[['none', 'None'], ['flat', 'Flat'], ['stack', 'Stackable']]} />
      {b.lid !== 'none' && <Length {...L} label="Lid fit" mm={b.lid_fit} set={s('lid_fit')} min={0.05} max={1} hint="Gap on each side" />}
    </Section>
  </>
}

export function RackOutside({ kind, value: r, set, unit, read }: P<Rack> & { kind: RackKind }) {
  const s = <K extends keyof Rack>(k: K) => (v: Rack[K]) => set({ ...r, [k]: v }, k), L = { unit, read }
  const cutter = kind === 'cutter', stand = r.hold === 'stand', tray = cutter && !stand, holes = kind !== 'wrench' && !tray
  // Published sizes belong to combination wrenches, so other kinds start from estimates.
  const ends = (v: Rack['ends']) => set({ ...r, ends: v, sizes: r.sizes.map(s => ({ ...s, pins: Object.fromEntries(Object.entries(s.pins).filter(([, p]) => !p.published)) })) })
  const title = <label className="f"><span>Title</span><span className="in"><Entry text label="Title" value={r.title} placeholder="None" parse={t => t.length <= 40} onDone={t => s('title')(t.trim())} /></span></label>
  const step = r.base.half ? r.base.pitch / 2 : r.base.pitch
  return <>
    <Section title="Holder size" open sum={r.width || r.depth ? 'Set' : 'Auto'}>
      <Length {...L} label="Width" mm={r.width} set={s('width')} min={20} max={1000} auto="Auto" hint="The tools take as few rows as fit in it, and spread out to fill it. Leave empty to suit the tools" />
      <Length {...L} label="Depth" mm={r.depth} set={s('depth')} min={20} max={1000} auto="Auto" hint="Leave empty to suit the tools" />
      <p className="mut sm">Or pull the handles in the view. The rows rearrange to fit.{r.base.kind === 'grid' && ` With Gridfinity feet it goes in ${fmt(step, unit)} ${unit} steps.`}</p>
      {(r.width > 0 || r.depth > 0) && <button type="button" className="btn" onClick={() => set({ ...r, width: 0, depth: 0 })}>Back to automatic size</button>}
    </Section>
    {cutter && <Section title="Cutters" open>
      <Pick label="Kind" value={r.cutter} set={s('cutter')} options={Object.entries(cutters) as [Rack['cutter'], string][]} hint="Changes the picture, not the fit" />
      <Pick label="Kept" value={r.hold} set={h => set({ ...r, hold: h, seat: h === 'stand' ? Math.max(r.seat, 20) : r.seat }, 'hold')} options={[['lay', 'Lying in a tray'], ['case', 'In their cases'], ['stand', 'Standing up']]} />
      {title}
      {tray && <Check label="Press to tip up" on={r.tip_up} set={s('tip_up')} hint="Leaves a trough at the front. Push the front end down and the other end lifts" />}
      {tray && r.tip_up && <Length {...L} label="Trough length" mm={r.finger} set={s('finger')} max={100} auto="Auto" hint="Leave empty to suit the cutters. It never goes past the balance point of the shortest one" />}
      {tray && <Count label="Sits below dividers, %" value={Math.round(r.sunk * 100)} set={v => s('sunk')(v / 100)} min={20} max={95} step={5} />}
      {r.hold === 'lay' && <Pick label="Front end" value={r.hex} set={s('hex')} options={[['up', 'Shank'], ['down', 'Cutting end']]} />}
      {stand && <><Pick label="Cutting end" value={r.hex} set={s('hex')} options={[['up', 'Up'], ['down', 'Down']]} /><Length {...L} label="Hole depth" mm={r.seat} set={s('seat')} min={3} max={150} hint="Short cutters get shallower holes, so they still stick out" /></>}
    </Section>}
    {kind === 'wrench' && <Section title="Wrenches" open>
      <Pick label="Kind" value={r.ends} set={ends} options={[['combo', 'Combination'], ['open', 'Open ends'], ['box', 'Box ends']]} hint="Changing this clears the maker’s sizes, because they belong to combination wrenches" />
    </Section>}
    <Section title="Fit" open>
      <Length {...L} label={kind === 'wrench' ? 'Slot clearance' : tray ? 'Lane clearance' : cutter ? 'Hole clearance' : 'Pocket clearance'} mm={r.fit} set={s('fit')} min={0} max={5} hint="Added to the tool size" />
      {kind === 'socket' && <><Length {...L} label="Pocket depth" mm={r.seat} set={s('seat')} min={3} max={80} />
        <Pick label="Hex end" value={r.hex} set={s('hex')} options={[['up', 'Up'], ['down', 'Down']]} />
</>}
      {kind === 'collet' && <Count label="Sits in its pocket, %" value={Math.round(r.sit * 100)} set={v => s('sit')(v / 100)} min={30} max={75} step={5} />}
      {(kind === 'socket' || kind === 'collet') && <>
        <Check label="Magnet under each" on={r.hold_magnet} set={s('hold_magnet')} />
        {r.hold_magnet && r.base.kind === 'flat' && <><Length {...L} label="Magnet hole" mm={r.base.magnet_d} set={v => set({ ...r, base: { ...r.base, magnet_d: v } }, 'md')} min={2} max={10} /><Length {...L} label="Magnet depth" mm={r.base.magnet_h} set={v => set({ ...r, base: { ...r.base, magnet_h: v } }, 'mh')} min={0.5} max={4} /></>}</>}
      {holes && !r.hold_magnet && <Check label="Drain holes" on={r.drain} set={s('drain')} hint="A hole through the floor under each tool, for chips and coolant" />}
      {holes && !r.hold_magnet && r.drain && <Length {...L} label="Drain hole" mm={r.drain_d} set={s('drain_d')} min={1} max={20} />}
      {kind === 'wrench' && <Length {...L} label="Rail length" mm={r.rail} set={s('rail')} max={60} auto="Auto" hint="How much of each wrench a rail holds. Leave empty to suit the labels" />}
    </Section>
    <Section title="Layout" open>
      {cutter && <Pick label="Rows" value={r.by_group ? 'group' : 'lines'} set={v => s('by_group')(v === 'group')} options={[['group', 'One per group'], ['lines', 'Set how many']]} />}
      {cutter && r.by_group
        ? r.width > 0 ? <p className="f"><span>Most in a row</span><span className="end mut">Set by the width</span></p> : <label className="f" title="A bigger group goes on to another row"><span>Most in a row</span><span className="in"><Entry label="Most in a row" value={r.wrap ? String(r.wrap) : ''} placeholder="No limit" parse={t => !t.trim() || (/^\d+$/.test(t.trim()) && +t >= 1 && +t <= 200)} onDone={t => s('wrap')(+t.trim())} /></span></label>
        : r.width > 0 ? <p className="f"><span>Rows</span><span className="end mut">Set by the width</span></p>
        : <Count label={cutter ? 'How many' : 'Rows'} value={r.lines} set={s('lines')} min={1} max={12} />}
      <Length {...L} label={tray ? 'Divider width' : cutter ? 'Space between holes' : 'Finger gap'} mm={r.gap} set={s('gap')} min={0.8} max={40} />
      {kind !== 'wrench' && !tray && (r.lines > 1 || r.width > 0 || cutter && r.by_group) && <Length {...L} label="Step up each row" mm={r.step} set={s('step')} max={60} />}
      <Pick label="Order" value={r.small_first ? 'up' : 'down'} set={v => s('small_first')(v === 'up')} options={[['up', 'Small to large'], ['down', 'Large to small']]} />
    </Section>
    {kind === 'wrench' && <Section title="Lean back" open sum={{ none: 'Upright', all: 'All', long: 'Large ones' }[r.lean]}>
      <Pick label="Lean wrenches" value={r.lean} set={s('lean')} options={[['none', 'None'], ['long', 'Large ones'], ['all', 'All']]} />
      {r.lean !== 'none' && <>
        <Length {...L} label="Height to fit" mm={r.lean_fit} set={s('lean_fit')} max={500} auto="Any" hint="Room from the bottom of the organizer to the top of the wrenches. The app finds the smallest lean that fits. Leave empty to set the lean yourself" />
        {!r.lean_fit && <Count label="Degrees" value={r.lean_deg} set={s('lean_deg')} min={5} max={65} step={5} />}
        {!r.lean_fit && r.lean === 'long' && <Length {...L} label="Longer than" mm={r.lean_over} set={s('lean_over')} max={2000} auto="Longer half" hint="Leans only the wrenches longer than this" />}
      </>}
    </Section>}
    <Edges value={r} set={set} {...L} hint="Goes on outside edges, rails and pocket openings" />
    <Section title="Rim" open={cutter} sum={r.rim_on ? 'Colored' : 'Plain'}><RimFields value={r} set={set} {...L} /></Section>
    <Section title="Labels" sum={r.label_style === 'none' ? 'Off' : 'On'}>
      <Pick label="Style" value={r.label_style} set={s('label_style')} options={[...styles, ['none', 'None']]} />
      {r.label_style !== 'none' && <Length {...L} label="Text height" mm={r.label_size} set={s('label_size')} min={2} max={20} />}
      {!cutter && holes && title}
      {kind === 'wrench' && r.label_style !== 'none' && <Check label="On both rails" on={r.label_back} set={s('label_back')} hint="Prints the sizes at the back too" />}
      {cutter && r.label_style !== 'none' && <Check label="Show the length" on={r.label_len} set={s('label_len')} hint="Adds the length you entered to each size, such as 1/2 x 3" />}
      {(cutter || holes && count(r) > r.sizes.length) && r.label_style !== 'none' && <Pick label="Label" value={r.label_each ? 'each' : 'once'} set={v => s('label_each')(v === 'each')} options={[['once', cutter ? 'Once per group' : 'Once per size'], ['each', cutter ? 'Every cutter' : 'Every tool']]} />}
      {(kind === 'wrench' || cutter) && r.label_style !== 'none' && <Pick label="Numbers read" value={r.label_turn} set={s('label_turn')} options={[['auto', 'Auto'], ['across', 'Across'], ['along', cutter ? 'Along the cutter' : 'Along the wrench']]} />}
    </Section>
    <Section title="Base" sum={r.base.kind === 'grid' ? 'Gridfinity feet' : 'Flat'}><BaseFields value={r.base} set={(v, t) => set({ ...r, base: v }, t)} unit={unit} read={read} /></Section>
  </>
}
