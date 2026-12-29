import { useRef, useState, type Dispatch, type ReactNode, type RefObject, type SetStateAction } from 'react'
import type { Core } from './engine/core.ts'
import type { Check } from './engine/files.ts'
import { Entry, Icon, Length, type Read } from './fields.tsx'
import { called, fmt, type Placed, type Project, type Unit } from './state.ts'
import type { Viewport } from './viewport.ts'

export interface Mode {
  core: Core; p: Project; set: (next: Project, tag?: string) => void
  view: Viewport | null; read: Read; show: (mm: number) => string
  menu: boolean; setMenu: Dispatch<SetStateAction<boolean>>; message: string; setMessage: (t: string) => void
  /** Sizes written in the view: width, depth and height, then the same for a selected organizer. */
  setDims: (d: Dim[]) => void
  /** Called when one of them is typed over. */
  onDim: RefObject<(which: number, mm: number) => void>
  /** The organizer to mark when the next drawer opens. */
  land: RefObject<string | null>
}
export interface Dim { mm: number; edit: boolean }

const DIMS = ['Width', 'Depth', 'Height']
/** A size in the view. Click it to type another. */
export function Callout({ el, k, dim, unit, read, show, set }: { el: RefObject<HTMLSpanElement | null>; k: number; dim?: Dim; unit: Unit; read: Read; show: (mm: number) => string; set: (mm: number) => void }) {
  const [open, setOpen] = useState(false), [bad, setBad] = useState(false), over = useRef(false), name = (k > 2 ? 'Selected: ' : '') + DIMS[k % 3]
  const start = () => { over.current = false; setBad(false); setOpen(true) }
  const end = (t: string | null) => {
    if (over.current) return
    const v = t === null ? null : read(t, unit)
    over.current = true; setOpen(false)
    if (v !== null && v > 0 && dim && Math.abs(v - dim.mm) > 0.0005 && t !== fmt(dim.mm, unit)) set(v)
  }
  return <span ref={el} className={'tag' + (k > 2 ? ' own' : '')} style={{ display: 'none' }}>{dim && (open && dim.edit
    ? <input type="text" inputMode="decimal" autoFocus aria-label={`${name}, ${unit}`} aria-invalid={bad} spellCheck={false} autoComplete="off" defaultValue={fmt(dim.mm, unit)} onFocus={e => e.target.select()}
        onChange={e => setBad(read(e.target.value, unit) === null)} onBlur={e => end(e.target.value)} onKeyDown={e => { e.stopPropagation(); if (e.key === 'Enter' && !bad) end(e.currentTarget.value); if (e.key === 'Escape') end(null) }} />
    : dim.edit ? <button type="button" title={`${name}. Click to change it`} aria-label={`${name} ${show(dim.mm)} ${unit}. Change it`} onClick={start}>{show(dim.mm)}</button> : <span title={name}>{show(dim.mm)}</span>)}</span>
}

/** What an organizer in the open drawer is called. */
export const Name = ({ p, i, set }: { p: Project; i: Placed; set: Mode['set'] }) =>
  <label className="f"><span>Name</span><span className="in"><Entry text label="Name" value={i.name ?? ''} placeholder={called(i.design, p.unit)} parse={t => t.length <= 60} onDone={t => set({ ...p, items: p.items.map(o => o.id === i.id ? { ...o, name: t.trim() || undefined } : o) })} /></span></label>

export const Line = ({ n, t, onClick }: { n: 'ok' | 'warn' | 'info'; t: string; onClick?: () => void }) =>
  <p className={'line ' + n}><Icon n={n} s={15} />{onClick ? <button type="button" onClick={onClick}>{t}</button> : <span>{t}</span>}</p>

export function download(name: string, data: BlobPart, type: string) {
  const a = document.createElement('a'), url = URL.createObjectURL(new Blob([data], { type }))
  a.href = url; a.download = name; a.click(); setTimeout(() => URL.revokeObjectURL(url), 10_000)
}

export type Job = { busy: string } | { checks: Check[]; ok: boolean; name: string } | null

export function Sheet<K extends string>(p: { options: [K, string, string][]; ready: boolean; run: (k: K) => void; job: Job; close: () => void; printer: Project['printer']; setPrinter: (v: Project['printer'], tag: string) => void; unit: Unit; read: Read; children?: ReactNode }) {
  const { job } = p
  return <div className="sheet" role="dialog" aria-label="Export">
    <div className="ttl"><b>Export</b><button type="button" className="ib" aria-label="Close" onClick={p.close}><Icon n="close" s={15} /></button></div>
    {job && 'busy' in job ? <p className="wait" role="status"><Icon n="busy" />{job.busy}</p> : <>
      {p.children}
      {p.options.map(([k, n, d]) => <button type="button" key={k} className="fmt" disabled={!p.ready} onClick={() => p.run(k)}><b>{n}</b><span className="mut">{d}</span></button>)}
      {job && <div className="result" role="status"><b>{job.ok ? `${job.name} saved to your downloads` : `${job.name} was not saved`}</b>{job.checks.map(c => <Line key={c.text} n={c.ok ? 'ok' : 'warn'} t={c.text} />)}</div>}
      <div className="bed"><span className="mut">Your printer’s build space</span>{(['Width', 'Depth', 'Height'] as const).map((n, i) => <Length key={n} label={n} mm={p.printer[i]} unit={p.unit} read={p.read} min={50} max={2000} set={v => p.setPrinter(p.printer.map((o, k) => k === i ? v : o) as Project['printer'], 'bed' + i)} />)}</div>
    </>}
  </div>
}
