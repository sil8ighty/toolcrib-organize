import { useState } from 'react'
import type { Base, Bin, EdgeStyle, Glue, Hang, Label, P4, Rack, Rim, Texture } from './engine/types.ts'
import { Check, Color, Count, Entry, Length, Pick, Section, type Read } from './fields.tsx'
import { FontPick, TexturePick } from './looks.tsx'
import { count, cutters, fmt, hangs, joined, rebase, splits, type RackKind, type Unit } from './state.ts'

interface P<T> { value: T; set: (v: T, tag?: string) => void; unit: Unit; read: Read }

/** Magnets sold everywhere, as width and height. Their pockets are a little bigger, for glue. */
const magnets = [[6, 2], [8, 3], [10, 3]]

/** Size of a pocket for a magnet, with the common ones a click away. */
export function MagnetSize({ d, h, set, unit, read, feet }: { d: number; h: number; set: (d: number, h: number, tag?: string) => void; unit: Unit; read: Read; feet?: boolean }) {
  const list = feet ? magnets.slice(0, 2) : magnets
  return <>
    <div className="seg" role="group" aria-label="Magnet size">{list.map(([a, b]) => <button type="button" key={a} aria-pressed={Math.abs(d - a - 0.5) < 0.01 && Math.abs(h - b - 0.4) < 0.01} onClick={() => set(a + 0.5, b + 0.4)}>{`${a} × ${b} mm`}</button>)}</div>
    <Length unit={unit} read={read} label="Pocket width" mm={d} set={v => set(v, h, 'magnet_d')} min={2} max={feet ? 10 : 25} hint="About 0.5 mm wider than the magnet leaves room for glue" />
    <Length unit={unit} read={read} label="Pocket depth" mm={h} set={v => set(d, v, 'magnet_h')} min={0.5} max={feet ? 4 : 10} hint="About 0.4 mm deeper than the magnet, so it ends up below the surface" />
  </>
}

/** Pockets for magnets that are glued in. */
export function MagnetFields<T extends Glue>({ value: v, set, unit, read, label = 'Magnet pockets underneath', feet }: P<T> & { label?: string; feet?: boolean }) {
  return <>
    <Check label={label} on={v.magnets} set={on => set({ ...v, magnets: on }, 'magnets')} hint="Glue magnets in to hold it to steel, such as a drawer or a tool chest" />
    {v.magnets && <MagnetSize d={v.magnet_d} h={v.magnet_h} set={(d, h, t) => set({ ...v, magnet_d: d, magnet_h: h }, t)} unit={unit} read={read} feet={feet} />}
  </>
}

function BaseFields({ value: b, set, unit, read, bin }: P<Base> & { bin?: boolean }) {
  const s = <K extends keyof Base>(k: K) => (v: Base[K]) => set({ ...b, [k]: v }, 'base.' + k), g = b.kind === 'grid', L = { unit, read }
  return <>
    <Pick label="Underside" value={b.kind} set={s('kind')} options={[['grid', 'Gridfinity feet'], ['flat', 'Flat']]} />
    <MagnetFields value={b} set={(v, t) => set(v, 'base.' + (t ?? 'magnets'))} {...L} feet={g} label={g ? 'Magnet pockets in the feet' : undefined} />
    {g && <>
      <Check label="Half-size feet" on={b.half} set={s('half')} hint="Lets the part sit on half steps of the grid" />
      {bin && <Check label="Light feet" on={b.light} set={s('light')} hint="Hollow feet that save plastic" />}
      <Check label="Screw holes" on={b.screws} set={s('screws')} />
      {b.screws && <Length {...L} label="Screw hole" mm={b.screw_d} set={s('screw_d')} min={1.5} max={5} />}
      <Length {...L} label="Grid size" mm={b.pitch} set={s('pitch')} min={30} max={100} hint="Standard Gridfinity is 42 mm" />
      <Length {...L} label="Gap between bins" mm={b.clearance} set={s('clearance')} min={0} max={2} />
    </>}
  </>
}

const walls: [Hang['hang'], string, string][] = [
  ['none', 'Nothing', 'M4 26h40M12 26V10h24v16'], ['screws', 'Screws', 'M6 3v24M10 7h4v20h22V13H14M6 10h8'],
  ['cleat', 'French cleat', 'M6 3v24M6 18h8V6L6 14M14 12h5v15h18V14H19M19 12V8l-5 5'], ['peg', 'Pegboard', 'M6 6V3h4v3M6 11h4v7H6zM6 23h4v4M15 8H9q-6 0-6-5M15 21H4M15 6v21h20V13H15'],
  ['skadis', 'SKÅDIS', 'M6 2h36v26H6zM13 6v6M24 11v7M35 6v6M13 18v6M35 18v6'], ['opengrid', 'openGrid', 'M3 2h42v26H3zM10 6h7l4 4v10l-4 4h-7l-4-4V10zM31 6h7l4 4v10l-4 4h-7l-4-4V10z'],
  ['magnets', 'Magnets', 'M13 4h7v11a4 4 0 0 0 8 0V4h7v11a11 11 0 0 1-22 0zM13 10h7M28 10h7'],
]

/** What a holder hangs on. All the choices are always in view. */
export function WallFields<T extends Hang>({ value: h, set, unit, read, only, pick }: P<T> & { only?: boolean; pick?: (v: Hang['hang']) => T }) {
  const s = <K extends 'cleat_t' | 'board_t' | 'peg_d' | 'slot_t'>(k: K) => (v: number) => set({ ...h, [k]: v }, k), L = { unit, read }, list = only ? walls.slice(1) : walls, now = only && h.hang === 'none' ? 'screws' : h.hang
  return <Section title="Hangs on" open sum={walls.find(w => w[0] === now)![1]}>
    <div className={'tiles walls' + (only ? ' three' : '')} role="group" aria-label="Hangs on">{list.map(([v, n, d]) => <button type="button" key={v} aria-pressed={now === v} onClick={() => { if (now !== v) set(pick ? pick(v) : { ...h, hang: v }) }}><svg viewBox="0 0 48 30" className="line"><path d={d} /></svg><span>{n}</span></button>)}</div>
    {now === 'cleat' && <><Length {...L} label="Cleat board thickness" mm={h.cleat_t} set={s('cleat_t')} min={9} max={40} />
      <p className="mut sm">The board on the wall has its top edge cut at 45°, with the point facing out. Hooks slide into the back.</p></>}
    {now === 'peg' && <><Length {...L} label="Hole width" mm={h.peg_d} set={s('peg_d')} min={4.7} max={10} hint="Often 6.35 mm or 7.1 mm (1/4 or 9/32 in)" /><Length {...L} label="Board thickness" mm={h.board_t} set={s('board_t')} min={2} max={8} />
      <p className="mut sm">Holes must be 25.4 mm (1 in) apart. Hooks slide into the back.</p></>}
    {now === 'skadis' && <><Length {...L} label="Board thickness" mm={h.slot_t} set={s('slot_t')} min={2} max={8} hint="IKEA’s own boards are 5 mm. Printed ones are often thinner" />
      <p className="mut sm">For boards with 5 × 15 mm slots, 40 mm apart in each row. Hooks slide into the back. Not made or endorsed by IKEA.</p></>}
    {now === 'opengrid' && <p className="mut sm">For openGrid Full and Lite boards, a 28 mm grid by David D (CC BY 4.0). Snaps go in the board, and the holder slides down onto them.</p>}
    {now === 'magnets' && <><MagnetSize d={h.steel_d} h={h.steel_h} set={(d, v, t) => set({ ...h, steel_d: d, steel_h: v }, t && 'steel.' + t)} {...L} />
      <p className="mut sm">For the side of a tool chest or any other flat steel. Glue the magnets into the pockets in the back.</p></>}
    {now === 'screws' && <p className="mut sm">The back rises above the holder, with countersunk holes a driver can reach.</p>}
  </Section>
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

/** Every compartment, joined or not, from the back left. */
function cells(b: Pick<Bin, 'cols' | 'rows' | 'merge'>): P4[] {
  const all: P4[] = [], list = joined(b as Bin)
  for (let j = b.rows.length - 1; j >= 0; j--) for (let i = 0; i < b.cols.length; i++) { const m = list.find(m => m[0] <= i && i <= m[2] && m[1] <= j && j <= m[3]) ?? [i, j, i, j]; if (m[0] === i && m[3] === j) all.push(m) }
  return all
}

/** A plan of the compartments, seen from above. Pick two to join everything between them. */
function Joins({ value: b, set }: { value: Bin; set: (m: P4[]) => void }) {
  const [first, setFirst] = useState<P4 | null>(null), [nx, ny] = [b.cols.length, b.rows.length], list = joined(b)
  const same = (a: P4, c: P4) => a.every((v, k) => v === c[k])
  const all = cells(b)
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

/** Compartments people often want. The front row comes first. */
const layouts: { name: string; make: Pick<Bin, 'cols' | 'rows' | 'merge'> }[] = [
  { name: 'Grid', make: { cols: [1, 1, 1, 1], rows: [1, 1, 1], merge: [] } },
  { name: 'Slots, bins', make: { cols: [1, 1, 1, 1], rows: [1, 1, 1], merge: [[0, 0, 0, 2], [1, 0, 1, 2]] } },
  { name: 'Long front', make: { cols: [1, 1, 1, 1], rows: [1, 1, 1], merge: [[0, 0, 3, 0]] } },
  { name: 'Big, small', make: { cols: [1, 1, 1, 1], rows: [1, 1, 1], merge: [[0, 0, 1, 2], [2, 0, 3, 0]] } },
]

export function BinInside({ value: b, set, unit, read }: P<Bin>) {
  const s = <K extends keyof Bin>(k: K) => (v: Bin[K]) => set({ ...b, [k]: v }, k), L = { unit, read }
  const n = b.cols.length * b.rows.length, joins = b.removable && b.cols.length > 1 ? [] : joined(b)
  /** Whether this one is part of a bigger compartment that has its own label. */
  const inside = (i: number) => { const x = i % b.cols.length, y = b.rows.length - 1 - Math.floor(i / b.cols.length); return joins.some(m => m[0] <= x && x <= m[2] && m[1] <= y && y <= m[3] && (m[0] !== x || m[3] !== y)) }
  const cups = b.cups && !b.slots, [from, setFrom] = useState(1)
  const names = <div className="labels">{Array.from({ length: Math.min(n, 60) }, (_, i) => i).filter(i => !inside(i)).map(i => <span className="in" key={i}><small>{i + 1}</small><Entry text label={`Label ${i + 1}`} placeholder="Label" value={b.labels[i] ?? ''} parse={t => t.length <= 40} onDone={t => { const l = Array.from({ length: n }, (_, k) => b.labels[k] ?? ''); l[i] = t.trim(); s('labels')(l) }} /></span>)}</div>
  const even = (k: 'cols' | 'rows') => (c: number) => set({ ...b, [k]: Array(c).fill(1) }, k)
  return <>
    <Section title="Compartments" open sum={`${b.cols.length} × ${b.rows.length}`}>
      {!b.slots && <Seg label="Compartment shape" value={cups ? 'cups' : 'square'} set={v => set({ ...b, cups: v === 'cups' }, 'cups')} options={[['square', 'Square'], ['cups', 'Round cups']]} />}
      <span className="mut">Ready-made layouts</span>
      <div className="tiles plan">{layouts.map(l => <button type="button" key={l.name} title={l.name} onClick={() => set({ ...b, removable: false, slots: false, ...l.make })}><svg viewBox="0 0 48 30">{cells(l.make).map((m, i) => { const w = 44 / l.make.cols.length, h = 26 / l.make.rows.length; return <rect key={i} x={2.6 + m[0] * w} y={2.6 + (l.make.rows.length - 1 - m[3]) * h} width={(m[2] - m[0] + 1) * w - 1.2} height={(m[3] - m[1] + 1) * h - 1.2} rx={1.5} /> })}</svg><span>{l.name}</span></button>)}</div>
      <Count label="Across" value={b.cols.length} set={even('cols')} min={1} max={24} />
      <Count label="Front to back" value={b.rows.length} set={even('rows')} min={1} max={24} />
      {b.cols.length > 1 && <label className="f" title="Relative widths, left to right. 1, 1, 2 makes the last one twice as wide"><span>Widths</span><span className="in"><Entry text label="Relative widths" value={b.cols.join(', ')} parse={shares} onDone={t => s('cols')(shares(t)!)} /></span></label>}
      {b.rows.length > 1 && <label className="f" title="Relative depths, front to back"><span>Depths</span><span className="in"><Entry text label="Relative depths" value={b.rows.join(', ')} parse={shares} onDone={t => s('rows')(shares(t)!)} /></span></label>}
      {b.cols.length * b.rows.length > 1 && <><Length {...L} label="Divider thickness" mm={b.divider} set={s('divider')} min={0.8} max={5} /><Length {...L} label="Lower dividers by" mm={b.divider_drop} set={s('divider_drop')} max={200} /></>}
      {n > 1 && n <= 60 && !(b.removable && b.cols.length > 1) && <Joins value={b} set={m => set({ ...b, merge: m })} />}
      {b.cols.length > 1 && !cups && <Check label="Slide-in dividers" on={b.removable} set={s('removable')} hint="Prints the left-to-right dividers as separate plates" />}
      {b.cols.length > 1 && b.removable && !cups && <Length {...L} label="Divider fit" mm={b.divider_fit} set={s('divider_fit')} max={1} hint="Extra room in the guides" />}
    </Section>
    <Section title="Movable plates" open={b.slots} sum={b.slots ? 'On' : 'Off'}>
      <Check label="Slotted lanes" on={b.slots} set={s('slots')} hint="Lanes from front to back for drills, taps and end mills. Labeled plates divide them and can be moved" />
      {b.slots && <>
        <Length {...L} label="Slot every" mm={b.slot_step} set={s('slot_step')} min={6} max={200} />
        <Check label="Round lane floors" on={b.cradle} set={s('cradle')} hint="Tools roll to the middle" />
        <Length {...L} label="Plate fit" mm={b.plate_fit} set={s('plate_fit')} max={0.5} hint="Gap on each side of a plate" />
        <Length {...L} label="Label height" mm={b.label_size} set={s('label_size')} min={3} max={20} />
        <FontPick label="Font, all text" value={b.font} set={s('font')} />
        <p className="mut sm">Plates in each lane, front to back, with commas between them. Commas alone make blank plates.</p>
        <div className="labels">{b.cols.map((_, i) => <span className="in" key={i}><small>{i + 1}</small><Entry text label={`Plates in lane ${i + 1}`} placeholder="1/4, 5/16, 3/8" value={b.plates[i] ?? ''} parse={t => t.length <= 400} onDone={t => s('plates')(b.cols.map((_, k) => k === i ? t.trim() : b.plates[k] ?? ''))} /></span>)}</div>
      </>}
    </Section>
    {cups && <Section title="Numbers in the bottoms" open sum={b.labels.some(Boolean) ? 'On' : 'None'}>
      <Count label="Start at" value={from} set={setFrom} min={0} max={999} />
      <div className="pair"><button type="button" className="btn" onClick={() => { let k = from; s('labels')(Array.from({ length: n }, (_, i) => inside(i) ? '' : String(k++))) }}>Number them</button><button type="button" className="btn" disabled={!b.labels.some(Boolean)} onClick={() => s('labels')([])}>Clear</button></div>
      <Length {...L} label="Text height" mm={b.label_size} set={s('label_size')} min={3} max={20} />
      <FontPick label="Font, all text" value={b.font} set={s('font')} />
      {names}
    </Section>}
    {!b.slots && !cups && <Section title="Scoop and floor" open sum={b.scoop ? 'Scoop' : 'No scoop'}>
      <Check label="Finger scoop" on={b.scoop} set={s('scoop')} />
      {b.scoop && <><Length {...L} label="Scoop radius" mm={b.scoop_r} set={s('scoop_r')} max={100} auto="Auto" hint="Leave empty to size it for the bin" /><Check label="Level with the lip" on={b.scoop_flush} set={s('scoop_flush')} hint="Stops small parts catching under the front lip" /></>}
      <Count label="Floor slope, degrees" value={b.slope} set={s('slope')} min={0} max={45} />
      <Length {...L} label="Floor rounding" mm={b.fillet} set={s('fillet')} max={10} />
    </Section>}
    {!b.slots && !cups && <Section title="Label tab" open sum={b.tab === 'none' ? 'Off' : 'On'}>
      <Pick label="Tab" value={b.tab} set={s('tab')} options={[['none', 'None'], ['full', 'Full width'], ['left', 'Left'], ['center', 'Center'], ['right', 'Right']]} />
      {b.tab !== 'none' && <>
        <Length {...L} label="Tab depth" mm={b.tab_depth} set={s('tab_depth')} min={5} max={40} />
        {b.tab !== 'full' && <Length {...L} label="Tab width" mm={b.tab_width} set={s('tab_width')} min={8} max={300} />}
        <Count label="Underside, degrees" value={b.tab_angle} set={s('tab_angle')} min={30} max={70} step={5} />
        <Pick label="Text" value={b.label_style === 'none' ? 'raised' : b.label_style} set={s('label_style')} options={styles} />
        <Length {...L} label="Text height" mm={b.label_size} set={s('label_size')} min={3} max={20} />
        <FontPick label="Font, all text" value={b.font} set={s('font')} />
        {names}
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
export function BinOutside({ value: b, set, unit, read, whole, sized }: P<Bin> & { whole?: boolean; sized?: boolean }) {
  const s = <K extends keyof Bin>(k: K) => (v: Bin[K]) => set({ ...b, [k]: v }, k), L = { unit, read }, g = b.base.kind === 'grid', texture: Texture = b.grip && b.texture.kind === 'none' ? { kind: 'ribs', size: 5, depth: 0.5 } : b.texture
  const side = ['Front', 'Back', 'Left', 'Right'], least = whole && !b.base.half ? 1 : 0.5
  return <>
    {!sized && !whole && <WallFields value={b} set={set} {...L} pick={hang => ({ ...rebase(b, { ...b.base, kind: hang === 'none' ? 'grid' : 'flat' }), hang })} />}
    {!sized && <Section title="Size" open>
      {g ? <><Count label="Width, cells" value={b.nx} set={s('nx')} min={least} max={20} step={least} /><Count label="Depth, cells" value={b.ny} set={s('ny')} min={least} max={20} step={least} /></>
        : <><Length {...L} label="Width" mm={b.width} set={s('width')} min={15} /><Length {...L} label="Depth" mm={b.depth} set={s('depth')} min={15} /></>}
      <BinHeight value={b} set={set} {...L} />
    </Section>}
    {(sized || whole || b.hang === 'none') && <Section title="Base" open sum={(g ? 'Gridfinity feet' : 'Flat') + (b.base.magnets ? ', magnets' : '')}><BaseFields bin value={b.base} set={(v, t) => set(rebase(b, v), t)} unit={unit} read={read} /></Section>}
    <Section title="Walls" sum={`${fmt(b.wall, unit)} ${unit}`}>
      <Length {...L} label="Wall thickness" mm={b.wall} set={s('wall')} min={0.4} max={2.6} />
      <Length {...L} label="Floor thickness" mm={b.floor} set={s('floor')} min={0.4} max={20} />
      <Length {...L} label="Inside corners" mm={b.corner} set={s('corner')} min={0.3} max={3.75} hint="Corner radius" />
      <Check label="Hexagon vents" on={b.vents} set={s('vents')} hint="Openings in the walls that save plastic" />
      {b.vents && <Length {...L} label="Vent size" mm={b.vent_size} set={s('vent_size')} min={3} max={30} />}
    </Section>
    <Section title="Texture" open sum={texture.kind === 'none' ? 'None' : 'On'}>
      <TexturePick value={texture} set={(t, tag) => set({ ...b, grip: false, texture: t }, tag)} {...L} />
      {texture.kind !== 'none' && <div className="two">{side.map((n, i) => <Check key={n} label={n} on={b.textured[i]} set={on => s('textured')(b.textured.map((c, k) => k === i ? on : c) as Bin['textured'])} />)}</div>}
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
    <Section title="Text on the sides" open sum={[b.front, ...b.sides].filter(Boolean).join(', ') || 'None'}>
      {side.map((n, i) => <label className="f" key={n}><span>{n}</span><span className="in"><Entry text label={`${n} text`} value={i ? b.sides[i - 1] : b.front} placeholder="None" parse={t => t.length <= 40} onDone={t => i ? s('sides')(b.sides.map((c, k) => k === i - 1 ? t.trim() : c) as Bin['sides']) : s('front')(t.trim())} /></span></label>)}
      <Length {...L} label="Text height" mm={b.front_size} set={s('front_size')} min={3} max={60} hint="Cut into the wall. It shrinks to fit" />
      <FontPick label="Font, all text" value={b.font} set={s('font')} />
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
      {b.lid !== 'none' && <><label className="f"><span>Text on the lid</span><span className="in"><Entry text label="Text on the lid" value={b.lid_text} placeholder="None" parse={t => t.length <= 40} onDone={t => s('lid_text')(t.trim())} /></span></label>
        {b.lid_text && <Length {...L} label="Letter height" mm={b.lid_text_size} set={s('lid_text_size')} min={3} max={100} />}</>}
    </Section>
  </>
}

/** Two or more choices that are always in view. */
const Seg = <V extends string>(p: { label: string; value: V; set: (v: V) => void; options: [V, string][] }) =>
  <div className="seg" role="group" aria-label={p.label}>{p.options.map(([v, n]) => <button type="button" key={v} aria-pressed={p.value === v} onClick={() => { if (p.value !== v) p.set(v) }}>{n}</button>)}</div>

export function RackOutside({ kind, value: r, set, unit, read, printer, placed, onRail }: P<Rack> & { kind: RackKind; printer: [number, number, number]; placed?: boolean; onRail?: () => void }) {
  const s = <K extends keyof Rack>(k: K) => (v: Rack[K]) => set({ ...r, [k]: v }, k), L = { unit, read }
  const cutter = kind === 'cutter', stand = r.hold === 'stand', tray = cutter && !stand, blocks = (kind === 'wrench' || kind === 'hand') && r.hold === 'blocks', down = kind === 'socket' && r.hold === 'down', hand = kind === 'hand', slant = kind === 'slant', rail = kind === 'rail', steps = kind === 'steps', hung = rail || hangs(kind) && r.hang !== 'none', holes = !hand && !slant && !rail && !steps && kind !== 'wrench' && !tray && !down
  // Published sizes belong to combination wrenches, so other kinds start from estimates.
  const ends = (v: Rack['ends']) => set({ ...r, ends: v, sizes: r.sizes.map(s => ({ ...s, pins: Object.fromEntries(Object.entries(s.pins).filter(([, p]) => !p.published)) })) })
  const title = <label className="f"><span>Title</span><span className="in"><Entry text label="Title" value={r.title} placeholder="None" parse={t => t.length <= 40} onDone={t => s('title')(t.trim())} /></span></label>
  const step = r.base.half ? r.base.pitch / 2 : r.base.pitch
  return <>
    {!placed && hangs(kind) && <WallFields value={r} set={set} {...L} only={rail} pick={hang => ({ ...r, hang, base: { ...r.base, kind: (hang === 'none' && !steps ? 'grid' : 'flat') as Base['kind'] } })} />}
    {!placed && onRail && !hangs(kind) && <Section title="On a wall" open>
      <button type="button" className="btn" onClick={onRail}>Hang these on a tool rail</button>
      <p className="mut sm">These are too long to hold flat against a wall, so they hang from a shelf. This replaces the list on the Tool rail tab.</p>
    </Section>}
    {kind === 'wrench' && <Section title="Style" open>
      <Seg label="Style" value={blocks ? 'blocks' : 'lay'} set={s('hold')} options={[['lay', 'One rack'], ['blocks', 'Linked blocks']]} />
      {blocks && <><span className="mut">Wrenches in each block</span>
        <Seg label="Wrenches in each block" value={String(r.each ?? 0)} set={v => s('each')(+v)} options={[['0', 'Auto'], ['1', '1'], ['2', '2'], ['3', '3']]} />
        <p className="mut sm">Each block is one Gridfinity unit. Small blocks hold three wrenches, medium two and large one. A wrench that needs more room gets it.</p></>}
    </Section>}
    {hand && <Section title="Style" open>
      <Seg label="Style" value={blocks ? 'blocks' : 'lay'} set={s('hold')} options={[['lay', 'Fitted tray'], ['blocks', 'Linked blocks']]} />
      <Check label="Turn every other one round" on={r.nest} set={s('nest')} hint="Handles lie beside shafts, so more tools go in the same width" />
      {!blocks && <Check label="Finger channel" on={r.trough} set={s('trough')} hint="A channel across the tray, to get under a tool and lift it" />}
      {blocks && <><span className="mut">Tools in each block</span>
        <Seg label="Tools in each block" value={String(r.each ?? 0)} set={v => s('each')(+v)} options={[['0', 'Auto'], ['1', '1'], ['2', '2'], ['3', '3']]} />
        <p className="mut sm">Each block is one Gridfinity unit, and the shafts lie across it. A tool that needs more room gets it.</p></>}
    </Section>}
    {slant && <Section title="Dividers" open>
      <Count label="Lean, degrees" value={r.lean_deg} set={s('lean_deg')} min={0} max={45} step={5} />
      <Length {...L} label="Height" mm={r.fin_h} set={s('fin_h')} min={15} max={250} />
      <Length {...L} label="Front to back" mm={r.fin_d} set={s('fin_d')} min={20} max={300} />
      <Length {...L} label="Thickness" mm={r.fin} set={s('fin')} min={1.2} max={12} />
      <Check label="Round notch" on={r.notch} set={s('notch')} hint="Room to reach in and pull one out" />
      <Check label="Colored tips" on={r.rim_on} set={v => set({ ...r, rim_on: v, rim_h: v ? Math.max(r.rim_h, 8) : r.rim_h })} hint="Prints the tops in a second color, with one filament change" />
    </Section>}
    {kind === 'socket' && <Section title="Style" open>
      <Seg label="Style" value={down ? 'down' : 'lay'} set={s('hold')} options={[['lay', 'Standing'], ['down', 'Lying down']]} />
    </Section>}
    {splits(kind, r) && <Section title="Print in pieces" open={r.split} sum={r.split ? 'Split' : 'One piece'}>
      <Seg label="Print in pieces" value={r.split ? 'split' : 'one'} set={v => set({ ...r, split: v === 'split', bed: [printer[0], printer[1]] })} options={[['one', 'One piece'], ['split', 'Fit my printer']]} />
      <p className="mut sm">A holder longer than your printer is cut between the tools, never through one. {r.base.kind === 'grid' && !hung ? 'The baseplate holds the pieces in line.' : 'Small printed links join the pieces underneath.'} Set your printer’s size under Export.</p>
    </Section>}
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
    {!slant && <Section title="Fit" open>
      <Length {...L} label={hand || rail || steps ? 'Clearance' : kind === 'wrench' ? 'Slot clearance' : tray ? 'Lane clearance' : cutter ? 'Hole clearance' : 'Pocket clearance'} mm={r.fit} set={s('fit')} min={0} max={5} hint="Added to the tool size" />
      {rail && <Length {...L} label="Shelf thickness" mm={r.seat} set={s('seat')} min={8} max={40} hint="The labels go on its front edge, so it gets thicker to fit them" />}
      {kind === 'socket' && !down && <><Length {...L} label="Pocket depth" mm={r.seat} set={s('seat')} min={3} max={80} />
        <Pick label="Hex end" value={r.hex} set={s('hex')} options={[['up', 'Up'], ['down', 'Down']]} /></>}
      {down && <><Count label="Sits in its groove, %" value={Math.round(r.sunk * 100)} set={v => s('sunk')(v / 100)} min={25} max={90} step={5} />
        <Pick label="End by the numbers" value={r.hex} set={s('hex')} options={[['up', 'Drive end'], ['down', 'Hex end']]} /></>}
      {kind === 'collet' && <Count label="Sits in its pocket, %" value={Math.round(r.sit * 100)} set={v => s('sit')(v / 100)} min={30} max={75} step={5} />}
      {(kind === 'socket' && !down || kind === 'collet') && <>
        <Check label="Magnet under each" on={r.hold_magnet} set={s('hold_magnet')} />
        {r.hold_magnet && !(r.base.magnets && !hung) && <><MagnetSize d={r.base.magnet_d} h={r.base.magnet_h} set={(d, h, t) => set({ ...r, base: { ...r.base, magnet_d: d, magnet_h: h } }, t)} {...L} /></>}</>}
      {holes && !r.hold_magnet && <Check label="Drain holes" on={r.drain} set={s('drain')} hint="A hole through the floor under each tool, for chips and coolant" />}
      {holes && !r.hold_magnet && r.drain && <Length {...L} label="Drain hole" mm={r.drain_d} set={s('drain_d')} min={1} max={20} />}
      {kind === 'wrench' && !blocks && <Length {...L} label="Rail length" mm={r.rail} set={s('rail')} max={60} auto="Auto" hint="How much of each wrench a rail holds. Leave empty to suit the labels" />}
      {hand && !blocks && <Count label="Sits below the top, %" value={Math.round(r.sunk * 100)} set={v => s('sunk')(v / 100)} min={30} max={95} step={5} />}
    </Section>}
    <Section title="Layout" open>
      {cutter && <Pick label="Rows" value={r.by_group ? 'group' : 'lines'} set={v => s('by_group')(v === 'group')} options={[['group', 'One per group'], ['lines', 'Set how many']]} />}
      {cutter && r.by_group
        ? r.width > 0 ? <p className="f"><span>Most in a row</span><span className="end mut">Set by the width</span></p> : <label className="f" title="A bigger group goes on to another row"><span>Most in a row</span><span className="in"><Entry label="Most in a row" value={r.wrap ? String(r.wrap) : ''} placeholder="No limit" parse={t => !t.trim() || (/^\d+$/.test(t.trim()) && +t >= 1 && +t <= 200)} onDone={t => s('wrap')(+t.trim())} /></span></label>
        : r.width > 0 ? <p className="f"><span>Rows</span><span className="end mut">Set by the width</span></p>
        : !rail && <Count label={cutter ? 'How many' : 'Rows'} value={r.lines} set={s('lines')} min={1} max={12} />}
      {!slant && <Length {...L} label={hand ? 'Wall between' : rail || steps ? 'Space between' : tray ? 'Divider width' : cutter ? 'Space between holes' : 'Finger gap'} mm={r.gap} set={s('gap')} min={0.8} max={40} />}
      {steps && <Length {...L} label="Step up each row" mm={r.step} set={s('step')} max={80} hint="0 makes one flat top" />}
      {(kind === 'socket' || kind === 'collet' || cutter) && !tray && !down && (r.lines > 1 || r.width > 0 || cutter && r.by_group) && <Length {...L} label="Step up each row" mm={r.step} set={s('step')} max={60} />}
      <Pick label="Order" value={r.small_first ? 'up' : 'down'} set={v => s('small_first')(v === 'up')} options={steps ? [['up', 'Short in front'], ['down', 'As listed']] : hand || slant || rail ? [['up', 'As listed'], ['down', 'Other way round']] : [['up', 'Small to large'], ['down', 'Large to small']]} />
    </Section>
    {kind === 'wrench' && !blocks && <Section title="Lean back" open sum={{ none: 'Upright', all: 'All', long: 'Large ones' }[r.lean]}>
      <Pick label="Lean wrenches" value={r.lean} set={s('lean')} options={[['none', 'None'], ['long', 'Large ones'], ['all', 'All']]} />
      {r.lean !== 'none' && <>
        <Length {...L} label="Height to fit" mm={r.lean_fit} set={s('lean_fit')} max={500} auto="Any" hint="Room from the bottom of the organizer to the top of the wrenches. The app finds the smallest lean that fits. Leave empty to set the lean yourself" />
        {!r.lean_fit && <Count label="Degrees" value={r.lean_deg} set={s('lean_deg')} min={5} max={65} step={5} />}
        {!r.lean_fit && r.lean === 'long' && <Length {...L} label="Longer than" mm={r.lean_over} set={s('lean_over')} max={2000} auto="Longer half" hint="Leans only the wrenches longer than this" />}
      </>}
    </Section>}
    <Edges value={r} set={set} {...L} hint="Goes on outside edges, rails and pocket openings" />
    {!blocks && <Section title="Rim" open={cutter} sum={r.rim_on ? 'Colored' : 'Plain'}><RimFields value={r} set={set} {...L} /></Section>}
    <Section title="Labels" sum={r.label_style === 'none' ? 'Off' : 'On'}>
      <Pick label="Style" value={r.label_style} set={s('label_style')} options={[...styles, ['none', 'None']]} />
      {r.label_style !== 'none' && <Length {...L} label="Text height" mm={r.label_size} set={s('label_size')} min={2} max={20} />}
      {r.label_style !== 'none' && <FontPick value={r.font} set={s('font')} />}
      {(!cutter && holes || down || steps || hand && !blocks) && title}
      {(kind === 'wrench' || blocks) && r.label_style !== 'none' && <Check label={blocks ? 'At both ends' : 'On both rails'} on={r.label_back} set={s('label_back')} hint="Prints the sizes at the back too" />}
      {cutter && r.label_style !== 'none' && <Check label="Show the length" on={r.label_len} set={s('label_len')} hint="Adds the length you entered to each size, such as 1/2 x 3" />}
      {(cutter || holes && count(r) > r.sizes.length) && r.label_style !== 'none' && <Pick label="Label" value={r.label_each ? 'each' : 'once'} set={v => s('label_each')(v === 'each')} options={[['once', cutter ? 'Once per group' : 'Once per size'], ['each', cutter ? 'Every cutter' : 'Every tool']]} />}
      {(kind === 'wrench' || cutter || down || hand || slant || steps) && r.label_style !== 'none' && <Pick label="Numbers read" value={r.label_turn} set={s('label_turn')} options={[['auto', 'Auto'], ['across', 'Across'], ['along', cutter ? 'Along the cutter' : down ? 'Along the socket' : hand ? 'Along the tool' : slant ? 'Along the slot' : steps ? 'Front to back' : 'Along the wrench']]} />}
    </Section>
    {!hung && <Section title="Base" open sum={(r.base.kind === 'grid' ? 'Gridfinity feet' : 'Flat') + (r.base.magnets ? ', magnets' : '')}><BaseFields value={r.base} set={(v, t) => set({ ...r, base: v }, t)} unit={unit} read={read} /></Section>}
  </>
}
