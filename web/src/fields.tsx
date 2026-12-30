import { createContext, useContext, useEffect, useId, useState, type ReactNode } from 'react'
import { icons } from './icons.ts'
import { fmt, type Unit } from './state.ts'

export const Icon = ({ n, s = 18 }: { n: keyof typeof icons; s?: number }) =>
  <svg className="ico" width={s} height={s} viewBox="0 0 24 24" fill="none" aria-hidden="true" dangerouslySetInnerHTML={{ __html: icons[n] }} />

/** Text box that keeps what is typed until Enter or leaving the box. */
export function Entry(p: { label: string; value: string; parse: (t: string) => unknown; onDone: (t: string) => void; className?: string; placeholder?: string; title?: string; text?: boolean; step?: (up: boolean, big: boolean) => void }) {
  const [draft, setDraft] = useState<string | null>(null)
  const bad = draft !== null && draft !== p.value && !p.parse(draft)
  useEffect(() => setDraft(null), [p.value])
  const done = () => { if (draft !== null && draft !== p.value && !bad) p.onDone(draft); setDraft(null) }
  return <input type="text" inputMode={p.text ? 'text' : 'decimal'} aria-label={p.label} aria-invalid={bad} title={p.title} placeholder={p.placeholder} className={p.className} spellCheck={false} autoComplete="off"
    value={draft ?? p.value} onFocus={e => e.target.select()} onChange={e => setDraft(e.target.value)} onBlur={done}
    onKeyDown={e => {
      if (e.key === 'Enter') { done(); (e.target as HTMLInputElement).select() }
      if (e.key === 'Escape') { setDraft(null); (e.target as HTMLInputElement).blur() }
      if (p.step && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) { e.preventDefault(); setDraft(null); p.step(e.key === 'ArrowUp', e.shiftKey) }
    }} />
}

export type Read = (text: string, unit: Unit) => number | null

export function Length(p: { label: string; mm: number; unit: Unit; read: Read; set: (mm: number) => void; min?: number; max?: number; auto?: string; hint?: string }) {
  const { min = 0, max = 1000 } = p
  const ok = (v: number | null): v is number => v !== null && v >= min - 1e-9 && v <= max + 1e-9
  const inch = p.unit === 'in', one = inch ? 25.4 / 32 : 0.5
  return <label className="f" title={p.hint}><span>{p.label}</span><span className="in">
    <Entry label={p.label} value={p.auto && p.mm === 0 ? '' : fmt(p.mm, p.unit)} placeholder={p.auto}
      parse={t => (p.auto && !t.trim()) || ok(p.read(t, p.unit))} onDone={t => p.set(t.trim() ? p.read(t, p.unit)! : 0)}
      step={(up, big) => p.set(Math.min(max, Math.max(min, +(p.mm + (up ? 1 : -1) * one * (big ? 10 : 1)).toFixed(6))))} />
    <span className="u">{p.unit}</span></span></label>
}

export function Count(p: { label: string; value: number; set: (n: number) => void; min: number; max: number; step?: number; unit?: string }) {
  const s = p.step ?? 1, go = (n: number) => p.set(Math.min(p.max, Math.max(p.min, +n.toFixed(4))))
  const read = (t: string) => { const v = Number(t.trim()); return t.trim() && v >= p.min && v <= p.max && Math.abs(v / s - Math.round(v / s)) < 1e-6 ? v : null }
  return <div className="f"><span id={undefined}>{p.label}</span><span className="in step">
    <button type="button" aria-label={`Less: ${p.label}`} disabled={p.value <= p.min} onClick={() => go(p.value - s)}>−</button>
    <Entry label={p.label} value={String(p.value)} parse={t => read(t) !== null} onDone={t => go(read(t)!)} step={up => go(p.value + (up ? s : -s))} />
    <button type="button" aria-label={`More: ${p.label}`} disabled={p.value >= p.max} onClick={() => go(p.value + s)}>+</button></span></div>
}

export function Pick<V extends string>(p: { label: string; value: V; set: (v: V) => void; options: [V, string][]; hint?: string }) {
  return <label className="f" title={p.hint}><span>{p.label}</span><select value={p.value} onChange={e => p.set(e.target.value as V)}>{p.options.map(([v, n]) => <option key={v} value={v}>{n}</option>)}</select></label>
}

export const Check = (p: { label: string; on: boolean; set: (on: boolean) => void; hint?: string }) =>
  <label className="chk" title={p.hint}><input type="checkbox" checked={p.on} onChange={e => p.set(e.target.checked)} />{p.label}</label>

/** Common filament colors, plus any other. */
const filaments = [['#e8702a', 'Orange'], ['#c8362c', 'Red'], ['#f2c230', 'Yellow'], ['#3f9142', 'Green'], ['#2f6fb5', 'Blue'], ['#7a4fa3', 'Purple'], ['#f2f2f0', 'White'], ['#1f2123', 'Black']] as const
export function Color(p: { label: string; value: string; set: (hex: string) => void }) {
  const now = p.value.toLowerCase(), own = !filaments.some(f => f[0] === now)
  return <div className="f col"><span>{p.label}</span><span className="dots" role="group" aria-label={p.label}>
    {filaments.map(([hex, name]) => <button type="button" key={hex} aria-label={name} title={name} aria-pressed={now === hex} style={{ background: hex }} onClick={() => p.set(hex)} />)}
    <label className={own ? 'on' : ''} title="Any other color"><input type="color" aria-label="Any other color" value={now} onChange={e => p.set(e.target.value)} /></label>
  </span></div>
}

/** Remembers which sections are open by title, for a panel that comes and goes. */
export const Folds = createContext<Map<string, boolean> | null>(null)

/** Section that folds, showing a summary of what is inside. */
export function Section(p: { title: string; sum?: string; open?: boolean; children: ReactNode }) {
  const kept = useContext(Folds), [open, setOpen] = useState(kept ? kept.get(p.title) ?? false : p.open ?? false), id = useId()
  return <section className="fold"><button type="button" aria-expanded={open} aria-controls={id} onClick={() => { kept?.set(p.title, !open); setOpen(!open) }}><b>{p.title}</b><span className="mut">{open ? '' : p.sum}</span><Icon n="chev" s={13} /></button>{open && <div id={id} className="body">{p.children}</div>}</section>
}
