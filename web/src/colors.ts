// Which section of a design has which color, and ready schemes.
import type { Painted, Rim, Zone } from './engine/types.ts'

/** Common filament colors. */
export const filaments = [['#f2f2f0', 'White'], ['#b4b9c0', 'Gray'], ['#5b6067', 'Dark gray'], ['#1f2123', 'Black'], ['#c8362c', 'Red'], ['#e8702a', 'Orange'], ['#f2c230', 'Yellow'], ['#3f9142', 'Green'], ['#2a9d9a', 'Teal'], ['#2f6fb5', 'Blue'], ['#1d3557', 'Navy'], ['#7a4fa3', 'Purple'], ['#d9669b', 'Pink'], ['#7a5236', 'Brown'], ['#d8c49a', 'Tan']] as const
/** What a body without a color gets in a file, and letters that were always apart. */
export const GRAY = '#d3d4d9', INK = '#457b9d'
/** Names for the other colors used here. */
const others: Record<string, string> = { [GRAY]: 'Any color', [INK]: 'Steel blue', '#3a3d42': 'Charcoal', '#d65f1e': 'Burnt orange', '#237e97': 'Deep teal', '#24452f': 'Dark green', '#4f7f45': 'Moss', '#f5ecd0': 'Cream', '#3f2a55': 'Dark purple', '#8a5aae': 'Violet', '#a9c4d6': 'Pale blue', '#9aa0a7': 'Cool gray' }
export const nameOf = (hex: string) => filaments.find(f => f[0] === hex.toLowerCase())?.[1] ?? others[hex.toLowerCase()] ?? hex.toUpperCase()

type Colored = Painted & Partial<Rim>
const HEX = /^#[0-9a-f]{6}$/i

/** The color someone gave a section, if they did. */
export const hue = (d: Colored, z: Zone): string | undefined => z === 'rim' ? d.rim_on ? d.rim_color : undefined : d.colors[z]
/** What a section looks like: its own color, or the body's. Nothing when neither has one. */
export const shade = (d: Colored, z: Zone): string | undefined => hue(d, z) ?? (z === 'text' ? d.colors.body ?? INK : d.colors.body)
export const painter = (d: Colored) => (s: { zone?: Zone }) => shade(d, s.zone ?? 'body')

/** Gives a section a color, or takes it away. */
export function tint<T extends Colored>(d: T, z: Zone, hex: string | null): T {
  if (z === 'rim') return hex ? { ...d, rim_on: true, rim_color: hex } : { ...d, rim_on: false }
  const { [z]: _, ...rest } = d.colors
  return { ...d, colors: hex ? { ...rest, [z]: hex } : rest }
}

/** Sections that become shapes of their own when they have a color. */
const split: Zone[] = ['base', 'text', 'pattern', 'pull']
/** The design as it is built. Only which sections are apart matters, not their colors, so picking another color builds nothing. */
export function shaped<T extends Colored>(d: T): T {
  const colors = Object.fromEntries(split.filter(z => d.colors?.[z]).map(z => [z, '#']))
  return { ...d, colors, ...('rim_on' in d ? { rim_color: '#' } : {}) }
}
export const keyOf = (d: Colored) => JSON.stringify(shaped(d))

/** The design in one color, for files that can't hold more. */
export const plain = <T extends Colored>(d: T): T => ({ ...d, colors: {}, ...('rim_on' in d ? { rim_on: false } : {}) })

/** Reads what an older file says about colors, and leaves out what isn't one. */
export function modern<T>(q: T): T {
  if (!q || typeof q !== 'object') return q
  const d = q as unknown as Colored & { label_style?: string }, two = d.label_style === 'top' || d.label_style === 'inlay'
  // Labels of those two styles always had a color of their own.
  const colors = { ...(two ? { text: INK } : {}), ...Object.fromEntries(Object.entries(d.colors ?? {}).filter(([, c]) => typeof c === 'string' && HEX.test(c))) }
  return { ...q, colors, base_h: Number.isFinite(d.base_h) ? d.base_h : 0, ...(two ? { label_style: d.label_style === 'top' ? 'raised' : 'engraved' } : {}), ...(d.rim_color !== undefined && !HEX.test(d.rim_color) ? { rim_color: '#e8702a' } : {}) }
}

export interface Scheme { name: string; main: string; accent: string; text: string }
/** Three filaments each. The letters stand out on both of the others. */
export const schemes: Scheme[] = [
  { name: 'Workshop', main: '#3a3d42', accent: '#d65f1e', text: '#f2f2f0' },
  { name: 'Signal', main: '#1f2123', accent: '#c8362c', text: '#f2f2f0' },
  { name: 'Hazard', main: '#f2c230', accent: '#f2f2f0', text: '#1f2123' },
  { name: 'Ocean', main: '#1d3557', accent: '#237e97', text: '#f2f2f0' },
  { name: 'Forest', main: '#24452f', accent: '#4f7f45', text: '#f5ecd0' },
  { name: 'Plum', main: '#3f2a55', accent: '#8a5aae', text: '#f2f2f0' },
  { name: 'Clean', main: '#f2f2f0', accent: '#a9c4d6', text: '#1d3557' },
  { name: 'Concrete', main: '#9aa0a7', accent: '#d8c49a', text: '#1f2123' },
]
/** Where a scheme's second and third colors go. The rest stay like the body. */
const places: Partial<Record<Zone, 'accent' | 'text'>> = { rim: 'accent', lid: 'accent', drawer: 'accent', bucket: 'accent', card: 'accent', text: 'text', pull: 'text', latch: 'text' }
export function dressed<T extends Colored>(d: T, s: Scheme, zones: Zone[]): T {
  let next = { ...plain(d), colors: { body: s.main } } as T
  for (const z of zones) if (places[z]) next = tint(next, z, s[places[z]])
  return next
}
export const wears = (d: Colored, s: Scheme, zones: Zone[]) => { const o = dressed(d, s, zones); return zones.every(z => hue(d, z) === hue(o, z)) }

/** One spool: its color, and the sections made of it. */
export interface Spool { hex: string; zones: Zone[] }
/** The filaments some parts need, the body's first. Files number them in this order. */
export function spools(parts: { zone?: Zone; color?: string }[]): Spool[] {
  const all: Spool[] = []
  for (const p of [...parts.filter(p => p.zone === 'body'), ...parts.filter(p => p.zone !== 'body')]) {
    const hex = (p.color ?? GRAY).toLowerCase(), z = p.zone ?? 'body', s = all.find(s => s.hex === hex)
    if (!s) all.push({ hex, zones: [z] }); else if (!s.zones.includes(z)) s.zones.push(z)
  }
  return all
}
