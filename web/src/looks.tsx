import { createContext, useContext, useState, type ReactNode } from 'react'
import type { Bin, OutlineKind, Samples, Texture } from './engine/types.ts'
import { Icon, Length, type Read } from './fields.tsx'
import type { Unit } from './state.ts'

/** Fonts, textures and outlines, drawn by the core. */
export const Looks = createContext<Samples>({ fonts: [], textures: [], outlines: [], forms: [], rails: [], stands: [] })

const Tile = (p: { name: string; on: boolean; pick: () => void; title?: string; children: ReactNode }) =>
  <button type="button" aria-pressed={p.on} title={p.title} onClick={p.pick}>{p.children}<span>{p.name}</span></button>

/** The name of each font in its own letters. The list opens under the one in use. */
export function FontPick(p: { value: string; set: (id: string) => void; label?: string }) {
  const { fonts } = useContext(Looks), [open, setOpen] = useState(false), now = fonts.find(f => f.id === p.value) ?? fonts[0], label = p.label ?? 'Font'
  const drawn = (f: Samples['fonts'][number]) => <svg viewBox={`-0.5 -2.5 ${f.w + 1} 16`} style={{ width: (f.w + 1) * 1.15 }} role="img" aria-label={f.name}><path d={f.d} fillRule="evenodd" /></svg>
  return <div className="stack fonts"><span>{label}</span>
    <button type="button" className="now" aria-expanded={open} aria-label={`${label}: ${now?.name}`} onClick={() => setOpen(!open)}>{now && drawn(now)}<Icon n="chev" s={13} /></button>
    {open && <div className="puts" role="group" aria-label={label}>{fonts.map(f => <button type="button" key={f.id} aria-pressed={f === now} aria-label={f.name} onClick={() => { p.set(f.id); setOpen(false) }}>{drawn(f)}</button>)}</div>}
  </div>
}

export function TexturePick({ value: v, set, unit, read }: { value: Texture; set: (t: Texture, tag?: string) => void; unit: Unit; read: Read }) {
  const { textures } = useContext(Looks)
  return <>
    <div className="tiles" role="group" aria-label="Texture">{textures.map(t => <Tile key={t.id} name={t.name} on={v.kind === t.id} pick={() => set({ ...v, kind: t.id })}><svg viewBox="0 0 48 30"><path d={t.d} /></svg></Tile>)}</div>
    {v.kind !== 'none' && <>
      <Length unit={unit} read={read} label="Spacing" mm={v.size} set={size => set({ ...v, size }, 'texture.size')} min={3} max={40} hint="From one piece to the next" />
      <Length unit={unit} read={read} label="Depth" mm={v.depth} set={depth => set({ ...v, depth }, 'texture.depth')} min={0.2} max={1.5} hint="Cut into the wall, so the outside stays the same size. 0.7 mm of wall always stays behind it" />
    </>}
  </>
}

export function OutlinePick(p: { value: OutlineKind; kinds: OutlineKind[]; set: (k: OutlineKind, ratio: number) => void }) {
  const { outlines } = useContext(Looks)
  return <div className="tiles" role="group" aria-label="Shape">{p.kinds.flatMap(k => outlines.filter(o => o.id === k)).map(o => <Tile key={o.id} name={o.name} on={p.value === o.id} pick={() => p.set(o.id, o.ratio)}><svg viewBox="-24 -17 48 34"><path d={o.d} /></svg></Tile>)}</div>
}

export type Start = 'grid' | 'open' | 'slots' | 'tray' | 'cup'
const plain: Partial<Bin> = { cols: [1], rows: [1], merge: [], labels: [], front: '', sides: ['', '', ''], tab: 'none', scoop: false, slope: 0, open_front: false, front_h: 0, front_run: 0, card: false, card_text: '', grip: false, slots: false, plates: [], vents: false, removable: false, divider_drop: 0, cutouts: [false, false, false, false], lid: 'none', wall: 1.2 }
const tex = (kind: Texture['kind'], size = 6): Texture => ({ kind, size, depth: 0.5 })
/** Ready-made kinds of bin: what each is made of, and the size it starts at. */
const starts: Record<Start, { name: string; hint: string; art: string; is: Partial<Bin>; at: Partial<Bin>; foot: 'grid' | 'flat' }> = {
  grid: { name: 'Gridfinity', hint: 'Bin with a label tab and a scoop', art: 'M9 9h30v13H9zM11 22l1.5 3h10l1.5-3M24 22l1.5 3h10l1.5-3M9 12h30', is: { texture: tex('none'), tab: 'full', scoop: true, lip: 'stack' }, at: { nx: 2, ny: 1, units: 6, custom_height: false }, foot: 'grid' },
  open: { name: 'Parts bin', hint: 'Stacks with the front open, with a label card that slides in', art: 'M8 27V21l9-4h22v10zM8 24.5h31M11 15v-5l8-4h20v10', is: { texture: tex('diamond'), lip: 'stack', open_front: true, card: true, card_text: 'M4 BOLTS' }, at: { nx: 2, ny: 3, units: 9, custom_height: false }, foot: 'grid' },
  slots: { name: 'Slotted tray', hint: 'Lanes for drills, taps and end mills, with labeled plates that move from slot to slot', art: 'M8 7h32v19H8zM18.7 7v19M29.3 7v19M8 13h10.7M8 20h10.7M18.7 16h10.6M29.3 11H40M29.3 19H40', is: { texture: tex('none'), lip: 'none', slots: true, cradle: true, cols: [1, 1, 1], plates: ['1/8, 3/16, 1/4', '5/16, 3/8', '1/2, 5/8'] }, at: { nx: 3, ny: 5, units: 5, custom_height: false }, foot: 'grid' },
  tray: { name: 'Tray', hint: 'Low and flat, for a bench or drawer', art: 'M5 14h38l-2 10H7zM5 14l4-4h30l4 4', is: { texture: tex('ribs', 5), lip: 'none', wall: 2 }, at: { width: 200, depth: 70, custom_height: true, height: 25 }, foot: 'flat' },
  cup: { name: 'Cup', hint: 'Tall, for pens and long tools', art: 'M16 8h16v19H16zM19.5 8V3M24 8V4M28.5 8V2', is: { texture: tex('ribs', 5), lip: 'none', wall: 2 }, at: { width: 80, depth: 80, custom_height: true, height: 105 }, foot: 'flat' },
}
export const startOf = (b: Bin): Start => b.slots ? 'slots' : b.open_front ? 'open' : b.base.kind === 'grid' ? 'grid' : (b.custom_height ? b.height : b.units * 7) > Math.min(b.width, b.depth) ? 'cup' : 'tray'

/** Turns a bin into another kind. Inside a drawer it keeps its size and feet. */
export function begin(b: Bin, k: Start, sized: boolean): Bin {
  const s = starts[k]
  return { ...b, ...plain, ...s.is, ...(sized ? {} : { ...s.at, base: { ...b.base, kind: s.foot, over: [0, 0, 0, 0] } }) }
}

export const StartPick = (p: { value: Start; set: (k: Start) => void; sized: boolean }) =>
  <div className="sec"><div className="tiles three" role="group" aria-label="Kind of bin">{(Object.keys(starts) as Start[]).filter(k => !p.sized || starts[k].foot === 'grid').map(k => <Tile key={k} name={starts[k].name} title={starts[k].hint} on={p.value === k} pick={() => p.set(k)}><svg viewBox="0 0 48 30" className="line"><path d={starts[k].art} /></svg></Tile>)}</div></div>
