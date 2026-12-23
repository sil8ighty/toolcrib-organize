import type { Base, Bin, EdgeStyle, Label, Rack, Rim } from './engine/types.ts'
import { Check, Color, Count, Entry, Length, Pick, Section, type Read } from './fields.tsx'
import { cutters, fmt, type RackKind, type Unit } from './state.ts'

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

export function BinInside({ value: b, set, unit, read }: P<Bin>) {
  const s = <K extends keyof Bin>(k: K) => (v: Bin[K]) => set({ ...b, [k]: v }, k), L = { unit, read }
  const n = b.cols.length * b.rows.length
  const even = (k: 'cols' | 'rows') => (c: number) => set({ ...b, [k]: Array(c).fill(1) }, k)
  return <>
    <Section title="Compartments" open sum={`${b.cols.length} × ${b.rows.length}`}>
      <Count label="Across" value={b.cols.length} set={even('cols')} min={1} max={24} />
      <Count label="Front to back" value={b.rows.length} set={even('rows')} min={1} max={24} />
      {b.cols.length > 1 && <label className="f" title="Relative widths, left to right. 1, 1, 2 makes the last one twice as wide"><span>Widths</span><span className="in"><Entry text label="Relative widths" value={b.cols.join(', ')} parse={shares} onDone={t => s('cols')(shares(t)!)} /></span></label>}
      {b.rows.length > 1 && <label className="f" title="Relative depths, front to back"><span>Depths</span><span className="in"><Entry text label="Relative depths" value={b.rows.join(', ')} parse={shares} onDone={t => s('rows')(shares(t)!)} /></span></label>}
      {b.cols.length * b.rows.length > 1 && <><Length {...L} label="Divider thickness" mm={b.divider} set={s('divider')} min={0.8} max={5} /><Length {...L} label="Lower dividers by" mm={b.divider_drop} set={s('divider_drop')} max={200} /></>}
      {b.cols.length > 1 && <Check label="Slide-in dividers" on={b.removable} set={s('removable')} hint="Prints the left-to-right dividers as separate plates" />}
      {b.cols.length > 1 && b.removable && <Length {...L} label="Divider fit" mm={b.divider_fit} set={s('divider_fit')} max={1} hint="Extra room in the guides" />}
    </Section>
    <Section title="Scoop and floor" open sum={b.scoop ? 'Scoop' : 'No scoop'}>
      <Check label="Finger scoop" on={b.scoop} set={s('scoop')} />
      {b.scoop && <><Length {...L} label="Scoop radius" mm={b.scoop_r} set={s('scoop_r')} max={100} auto="Auto" hint="Leave empty to size it for the bin" /><Check label="Level with the lip" on={b.scoop_flush} set={s('scoop_flush')} hint="Stops small parts catching under the front lip" /></>}
      <Count label="Floor slope, degrees" value={b.slope} set={s('slope')} min={0} max={45} />
      <Length {...L} label="Floor rounding" mm={b.fillet} set={s('fillet')} max={10} />
    </Section>
    <Section title="Label tab" open sum={b.tab === 'none' ? 'Off' : 'On'}>
      <Pick label="Tab" value={b.tab} set={s('tab')} options={[['none', 'None'], ['full', 'Full width'], ['left', 'Left'], ['center', 'Center'], ['right', 'Right']]} />
      {b.tab !== 'none' && <>
        <Length {...L} label="Tab depth" mm={b.tab_depth} set={s('tab_depth')} min={5} max={40} />
        {b.tab !== 'full' && <Length {...L} label="Tab width" mm={b.tab_width} set={s('tab_width')} min={8} max={300} />}
        <Count label="Underside, degrees" value={b.tab_angle} set={s('tab_angle')} min={30} max={70} step={5} />
        <Pick label="Text" value={b.label_style === 'none' ? 'raised' : b.label_style} set={s('label_style')} options={styles} />
        <Length {...L} label="Text height" mm={b.label_size} set={s('label_size')} min={3} max={20} />
        <div className="labels">{Array.from({ length: Math.min(n, 60) }, (_, i) => <span className="in" key={i}><small>{i + 1}</small><Entry text label={`Label ${i + 1}`} placeholder="Label" value={b.labels[i] ?? ''} parse={t => t.length <= 40} onDone={t => { const l = Array.from({ length: n }, (_, k) => b.labels[k] ?? ''); l[i] = t.trim(); s('labels')(l) }} /></span>)}</div>
      </>}
    </Section>
  </>
}

export function BinOutside({ value: b, set, unit, read }: P<Bin>) {
  const s = <K extends keyof Bin>(k: K) => (v: Bin[K]) => set({ ...b, [k]: v }, k), L = { unit, read }, g = b.base.kind === 'grid'
  const side = ['Front', 'Back', 'Left', 'Right']
  return <>
    <Section title="Size" open>
      {g ? <><Count label="Width, cells" value={b.nx} set={s('nx')} min={0.5} max={20} step={0.5} /><Count label="Depth, cells" value={b.ny} set={s('ny')} min={0.5} max={20} step={0.5} /></>
        : <><Length {...L} label="Width" mm={b.width} set={s('width')} min={15} /><Length {...L} label="Depth" mm={b.depth} set={s('depth')} min={15} /></>}
      {b.custom_height ? <Length {...L} label="Height" mm={b.height} set={s('height')} min={8} max={500} /> : <Count label={`Height, ${fmt(7, unit)} ${unit} units`} value={b.units} set={s('units')} min={1} max={60} />}
      <Check label="Exact height" on={b.custom_height} set={on => set({ ...b, custom_height: on, height: on ? b.units * 7 : b.height }, 'custom_height')} />
    </Section>
    <Section title="Base" sum={(g ? 'Gridfinity feet' : 'Flat') + (b.base.magnets ? ', magnets' : '')}><BaseFields bin value={b.base} set={(v, t) => set({ ...b, base: v }, t)} unit={unit} read={read} /></Section>
    <Section title="Walls" sum={`${fmt(b.wall, unit)} ${unit}`}>
      <Length {...L} label="Wall thickness" mm={b.wall} set={s('wall')} min={0.4} max={2.6} />
      <Length {...L} label="Floor thickness" mm={b.floor} set={s('floor')} min={0.4} max={20} />
      <Length {...L} label="Inside corners" mm={b.corner} set={s('corner')} min={0.3} max={3.75} hint="Corner radius" />
      <Check label="Hexagon vents" on={b.vents} set={s('vents')} hint="Openings in the walls that save plastic" />
      {b.vents && <Length {...L} label="Vent size" mm={b.vent_size} set={s('vent_size')} min={3} max={30} />}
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
  const cutter = kind === 'cutter', stand = r.hold === 'stand', tray = cutter && !stand
  return <>
    {cutter && <Section title="Cutters" open>
      <Pick label="Kind" value={r.cutter} set={s('cutter')} options={Object.entries(cutters) as [Rack['cutter'], string][]} hint="Changes the picture, not the fit" />
      <Pick label="Kept" value={r.hold} set={h => set({ ...r, hold: h, seat: h === 'stand' ? Math.max(r.seat, 20) : r.seat }, 'hold')} options={[['lay', 'Lying in a tray'], ['case', 'In their cases'], ['stand', 'Standing up']]} />
      <label className="f"><span>Title</span><span className="in"><Entry text label="Title" value={r.title} placeholder="None" parse={t => t.length <= 40} onDone={t => s('title')(t.trim())} /></span></label>
      {tray && <Check label="Press to tip up" on={r.tip_up} set={s('tip_up')} hint="Leaves a trough at the front. Push the front end down and the other end lifts" />}
      {tray && r.tip_up && <Length {...L} label="Trough length" mm={r.finger} set={s('finger')} max={100} auto="Auto" hint="Leave empty to suit the cutters. It never goes past the balance point of the shortest one" />}
      {tray && <Count label="Sits below dividers, %" value={Math.round(r.sunk * 100)} set={v => s('sunk')(v / 100)} min={20} max={95} step={5} />}
      {r.hold === 'lay' && <Pick label="Front end" value={r.hex} set={s('hex')} options={[['up', 'Shank'], ['down', 'Cutting end']]} />}
      {stand && <><Pick label="Cutting end" value={r.hex} set={s('hex')} options={[['up', 'Up'], ['down', 'Down']]} /><Length {...L} label="Hole depth" mm={r.seat} set={s('seat')} min={3} max={150} hint="Short cutters get shallower holes, so they still stick out" /></>}
    </Section>}
    <Section title="Fit" open>
      <Length {...L} label={kind === 'wrench' ? 'Slot clearance' : tray ? 'Lane clearance' : cutter ? 'Hole clearance' : 'Pocket clearance'} mm={r.fit} set={s('fit')} min={0} max={5} hint="Added to the tool size" />
      {kind === 'socket' && <><Length {...L} label="Pocket depth" mm={r.seat} set={s('seat')} min={3} max={80} />
        <Pick label="Hex end" value={r.hex} set={s('hex')} options={[['up', 'Up'], ['down', 'Down']]} />
        <Check label="Magnet under each" on={r.hold_magnet} set={s('hold_magnet')} />
        {r.hold_magnet && r.base.kind === 'flat' && <><Length {...L} label="Magnet hole" mm={r.base.magnet_d} set={v => set({ ...r, base: { ...r.base, magnet_d: v } }, 'md')} min={2} max={10} /><Length {...L} label="Magnet depth" mm={r.base.magnet_h} set={v => set({ ...r, base: { ...r.base, magnet_h: v } }, 'mh')} min={0.5} max={4} /></>}</>}
    </Section>
    <Section title="Layout" open>
      {cutter && <Pick label="Rows" value={r.by_group ? 'group' : 'lines'} set={v => s('by_group')(v === 'group')} options={[['group', 'One per group'], ['lines', 'Set how many']]} />}
      {cutter && r.by_group
        ? <label className="f" title="A bigger group goes on to another row"><span>Most in a row</span><span className="in"><Entry label="Most in a row" value={r.wrap ? String(r.wrap) : ''} placeholder="No limit" parse={t => !t.trim() || (/^\d+$/.test(t.trim()) && +t >= 1 && +t <= 200)} onDone={t => s('wrap')(+t.trim())} /></span></label>
        : <Count label={cutter ? 'How many' : 'Rows'} value={r.lines} set={s('lines')} min={1} max={12} />}
      <Length {...L} label={tray ? 'Divider width' : cutter ? 'Space between holes' : 'Finger gap'} mm={r.gap} set={s('gap')} min={0.8} max={40} />
      {kind !== 'wrench' && !tray && (r.lines > 1 || cutter && r.by_group) && <Length {...L} label="Step up each row" mm={r.step} set={s('step')} max={60} />}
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
      {cutter && r.label_style !== 'none' && <Pick label="Label" value={r.label_each ? 'each' : 'once'} set={v => s('label_each')(v === 'each')} options={[['once', 'Once per group'], ['each', 'Every cutter']]} />}
      {(kind === 'wrench' || cutter) && r.label_style !== 'none' && <Pick label="Numbers read" value={r.label_turn} set={s('label_turn')} options={[['auto', 'Auto'], ['across', 'Across'], ['along', cutter ? 'Along the cutter' : 'Along the wrench']]} />}
    </Section>
    <Section title="Base" sum={r.base.kind === 'grid' ? 'Gridfinity feet' : 'Flat'}><BaseFields value={r.base} set={(v, t) => set({ ...r, base: v }, t)} unit={unit} read={read} /></Section>
  </>
}
