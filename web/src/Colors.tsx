import { useState, type ReactNode } from 'react'
import { dressed, hue, INK, nameOf, filaments, plain, schemes, tint, wears, type Scheme, type Spool } from './colors.ts'
import type { Painted, Rim, Zone } from './engine/types.ts'
import { Icon, Length, Section, type Read } from './fields.tsx'
import type { Unit } from './state.ts'

type Colored = Painted & Partial<Rim>
const names: Record<Zone, string> = { body: 'Body', base: 'Base', rim: 'Rim', lid: 'Lid', text: 'Text', pattern: 'Pattern', drawer: 'Drawers', pull: 'Drawer pulls', bucket: 'Bucket', latch: 'Latches', divider: 'Dividers', card: 'Label card', plate: 'Plates', link: 'Links', hook: 'Hooks' }
const hints: Partial<Record<Zone, string>> = { base: 'The bottom, as far up as you like', rim: 'The top edge, as far down as you like', pattern: 'Fills the texture level with the walls', text: 'Raised letters change color. Cut letters are filled level with the surface' }

/** A few filaments that go together, drawn as stripes. */
export const Schemes = ({ on, pick, clear, bare }: { on: (s: Scheme) => boolean; pick: (s: Scheme) => void; clear: () => void; bare: boolean }) =>
  <div className="schemes" role="group" aria-label="Color schemes">
    <button type="button" aria-pressed={bare} title="Every section in the same filament" onClick={clear}><i className="nil" /><span>One color</span></button>
    {schemes.map(s => <button type="button" key={s.name} aria-pressed={on(s)} title={`${s.name}: body, accents and text`} onClick={() => pick(s)}><i>{[s.main, s.accent, s.text].map(c => <b key={c} style={{ background: c }} />)}</i><span>{s.name}</span></button>)}
  </div>

/** One section's color. Click it to choose another. */
export function Swatches({ label, hint, value, same, like = 'body', root, set, open, toggle, children }: { label: string; hint?: string; value?: string; same?: string; /** What the body is called here. */ like?: string; /** The body itself, which the others follow. */ root?: boolean; set: (hex: string | null, tag?: string) => void; open: boolean; toggle: () => void; children?: ReactNode }) {
  const now = value?.toLowerCase(), own = !!now && !filaments.some(f => f[0] === now)
  return <div className="hue">
    <button type="button" className="row" aria-expanded={open} title={hint} onClick={toggle}><span>{label}</span><em>{value ? nameOf(value) : root ? 'Not set' : `Like the ${like}`}</em><i className={value ?? same ? '' : 'nil'} style={{ background: value ?? same }} /><Icon n="chev" s={12} /></button>
    {open && <div className="dots" role="group" aria-label={`${label} color`}>
      <button type="button" className="nil" aria-label={root ? 'Not set' : `Like the ${like}`} title={root ? 'Not set' : `Like the ${like}`} aria-pressed={!value} onClick={() => set(null)} />
      {filaments.map(([hex, name]) => <button type="button" key={hex} aria-label={name} title={name} aria-pressed={now === hex} style={{ background: hex }} onClick={() => set(hex)} />)}
      <label className={own ? 'on' : ''} title="Any other color"><input type="color" aria-label="Any other color" value={now ?? INK} onChange={e => set(e.target.value, 'pick')} /></label>
    </div>}
    {open && children}
  </div>
}

/** Colors for every section a design has. */
export function ColorFields<T extends Colored>({ value: v, set, zones, called, usual, unit, read, spools }: { value: T; set: (v: T, tag?: string) => void; zones: Zone[]; called?: Partial<Record<Zone, string>>; /** How high a colored base is unless asked, in mm. */ usual: number; unit: Unit; read: Read; spools: Spool[] }) {
  const [open, setOpen] = useState<Zone | null>(null), L = { unit, read }, body = v.colors.body
  const bare = zones.every(z => !hue(v, z))
  const title = (z: Zone) => called?.[z] ?? names[z]
  return <Section title="Colors" open sum={bare ? 'One color' : `${spools.length} filaments`}>
    <Schemes bare={bare} on={s => wears(v, s, zones)} pick={s => set(dressed(v, s, zones))} clear={() => set(plain(v))} />
    <div className="hues">{zones.map(z => <Swatches key={z} label={title(z)} hint={hints[z]} value={hue(v, z)} root={z === 'body'} like={title('body').toLowerCase()} same={z === 'body' ? undefined : body} open={open === z} toggle={() => setOpen(open === z ? null : z)} set={(hex, tag) => set(tint(v, z, hex), tag && `color.${z}`)}>
      {z === 'rim' && v.rim_on && <Length {...L} label="Color depth" mm={v.rim_h!} set={h => set({ ...v, rim_h: h }, 'rim_h')} min={0.4} max={200} hint="How far down from the top the color goes" />}
      {z === 'base' && v.colors.base && <Length {...L} label="Color height" mm={v.base_h || usual} set={h => set({ ...v, base_h: h }, 'base_h')} min={0.4} max={200} hint="How far up from the bottom the color goes" />}
    </Swatches>)}</div>
    {spools.length > 1 && <p className="mut sm">{spools.length} filaments. Export lists them in order.</p>}
  </Section>
}

/** The filaments an export uses, by number. */
export function SpoolList({ spools, called }: { spools: Spool[]; called?: Partial<Record<Zone, string>> }) {
  if (spools.length < 2) return null
  return <div className="spools"><span className="mut">Filaments to load, in this order</span><ol>{spools.map(s => <li key={s.hex}><i style={{ background: s.hex }} /><b>{nameOf(s.hex)}</b><span className="mut">{s.zones.map(z => (called?.[z] ?? names[z]).toLowerCase()).join(', ')}</span></li>)}</ol>
    <p className="mut sm">3MF files say which filament each section uses. Set the filament colors in your slicer to match.</p></div>
}
