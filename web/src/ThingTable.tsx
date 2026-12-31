import { useContext, useEffect, useState } from 'react'
import type { Rack, Samples, Stood } from './engine/types.ts'
import { Count, Entry, Section, type Read } from './fields.tsx'
import { Looks } from './looks.tsx'
import { fmt, measured, pin, type RackKind, type ResolvedRow, type Unit } from './state.ts'

interface Props {
  kind: RackKind; rack: Rack; rows: ResolvedRow[]; flagged: Set<number>; unit: Unit; read: Read
  set: (r: Rack, tag?: string) => void; focus: number | null; setFocus: (i: number | null) => void
}

/** A usual tool seen from above, drawn from its sizes. */
function Drawing({ dims: [l, hd, hl, sd, ed, el] }: { dims: Samples['forms'][number]['dims'] }) {
  const k = 44 / l, y = Math.min(1, 26 / (Math.max(hd, ed) * k * 1.4)) * k * 1.4, bar = (x: number, long: number, d: number, r: number) => <rect x={2 + x * k} y={15 - d * y / 2} width={long * k} height={d * y} rx={Math.min(r, d * y / 2)} />
  return <svg viewBox="0 0 48 30" className="solid">{bar(0, hl, hd, 3)}{bar(hl, l - hl, sd, 0.5)}{ed > sd && bar(l - el, el, ed, 4)}</svg>
}

/** A usual tool as it hangs from a rail. */
function Hanging({ shape, dims: [w, , t, , l] }: Stood) {
  const k = 26 / (l * 0.45 + 60), x = (v: number) => 24 - v / 2, box = (v: number, y: number, h: number, r = 0.6) => <rect x={x(v)} y={y} width={v} height={h} rx={r} />, a = Math.max(1.6, w * k), b = Math.min(40, t * k)
  return <svg viewBox="0 0 48 30" className="solid"><rect x="3" y="14" width="42" height="2.4" opacity=".45" />
    {box(a, 13, Math.min(15, l * 0.45 * k + 3))}
    {shape === 'pliers' ? <path d={`M22.5 14L${24 - b / 2} 8V1M25.5 14L${24 + b / 2} 8V1`} className="wire" /> : shape === 'hammer' ? box(b, 8, 6, 1.4) : shape === 'wrench' ? <circle cx="24" cy={14 - b / 2} r={b / 2} /> : box(Math.max(4, b), 1, 13, 2)}</svg>
}

/** A usual thing standing in a block. */
function Standing({ shape, dims: [w, , , t, l] }: Stood) {
  const k = l ? Math.min(24 / l, 42 / Math.max(w, t)) : 0, a = Math.max(2, w * k), b = Math.max(a, t * k)
  return <svg viewBox="0 0 48 30" className="solid"><path d={l ? 'M3 21h42v7H3z' : `M${24 - w / 3} 6v18h${w / 1.5}V6`} className={l ? 'low' : 'wire'} />
    {l > 0 && <><rect x={24 - a / 2} y={25 - l * k} width={a} height={l * k} rx={shape === 'rect' ? 0.5 : Math.min(1, a / 2)} />{b > a * 1.3 && <rect x={24 - b / 2} y={25 - l * k} width={b} height={l * k * 0.5} rx="1.5" />}</>}</svg>
}

/** Things that go by name: hand tools, what hangs or stands, and the slots of a slanted rack. */
export function ThingTable({ kind, rack, rows, flagged, unit, read, set, focus, setFocus }: Props) {
  const { forms, rails, stands } = useContext(Looks), stood = kind === 'rail' ? rails : kind === 'steps' ? stands : null, cols = measured(kind, rack), main = cols.filter(c => c.main), [many, setMany] = useState(1)
  useEffect(() => { setMany(1) }, [kind])
  const at = focus !== null && focus < rack.sizes.length ? focus : null, own = at !== null ? rack.sizes[at] : null, row = at !== null ? rows[at] : undefined
  const add = (sizes: Rack['sizes']) => { set({ ...rack, sizes: [...rack.sizes, ...sizes] }); setFocus(rack.sizes.length) }
  const change = (i: number, v: Partial<Rack['sizes'][number]>, tag?: string) => set({ ...rack, sizes: rack.sizes.map((s, k) => k === i ? { ...s, ...v } : s) }, tag)
  const move = (i: number, by: number) => { const l = [...rack.sizes]; [l[i], l[i + by]] = [l[i + by], l[i]]; set({ ...rack, sizes: l }); setFocus(i + by) }
  const remove = (i: number) => { set({ ...rack, sizes: rack.sizes.filter((_, k) => k !== i) }); setFocus(null) }
  const value = (i: number, k: string, name: string) => { const c = rows[i]?.dims[k]; return c && <Entry className={'v ' + c.s} label={`${name} of ${rack.sizes[i].size}`} value={fmt(c.v, unit)} parse={t => !t.trim() || (read(t, unit) ?? 0) > 0} onDone={t => set(pin(rack, [i], k, t.trim() ? read(t, unit) : null))} /> }
  const wide = rack.sizes.at(-1)?.pins.width?.v ?? 20
  return <>
    {stood ? [...new Set(stood.map(f => f.group))].map(g => <Section key={g} title={g} open sum="Press to add">
      <div className="tiles">{stood.filter(f => f.group === g).map(f => <button type="button" key={f.id} title={`Add ${f.name}: about ${fmt(f.dims[0], unit)} ${unit} wide`} onClick={() => add([{ size: f.name.replace(' driver', '').replace(/,.*/, ''), form: f.id, pins: {} }])}>{kind === 'rail' ? <Hanging {...f} /> : <Standing {...f} />}<span>{f.name}</span></button>)}</div>
    </Section>) : kind === 'hand' ? [...new Set(forms.map(f => f.group))].map(g => <Section key={g} title={g} open sum="Press to add">
      <div className="tiles">{forms.filter(f => f.group === g).map(f => <button type="button" key={f.id} title={`Add ${f.name}: about ${fmt(f.dims[0], unit, unit === 'in' ? 1 : 0)} ${unit} long`} onClick={() => add([{ size: f.name, form: f.id, pins: {} }])}><Drawing dims={f.dims} /><span>{f.name}</span></button>)}</div>
    </Section>)
      : <Section title="Add slots" open>
        <Count label="How many" value={many} set={setMany} min={1} max={20} />
        <button type="button" className="btn" onClick={() => add(Array.from({ length: many }, (_, k) => ({ size: `Slot ${rack.sizes.length + k + 1}`, pins: { width: { v: wide } } })))}>Add {many === 1 ? 'a slot' : `${many} slots`}</button>
      </Section>}
    <div className="tablebox"><table className="things">
      <thead><tr><th scope="col">Name</th>{main.map(c => <th key={c.key} scope="col" title={c.help}>{c.short}</th>)}</tr></thead>
      <tbody>{rack.sizes.map((s, i) => <tr key={i} className={(i === at ? 'on' : '') + (flagged.has(i) ? ' flag' : '')} onClick={() => setFocus(i)}>
        <td><Entry text label={`Name of number ${i + 1}`} value={s.label || s.size} parse={t => !!t.trim() && t.length <= 24} onDone={t => t.trim() && change(i, { size: t.trim(), label: null })} />{(s.qty ?? 1) > 1 && <span className="mut"> ×{s.qty}</span>}</td>
        {main.map(c => <td key={c.key}>{value(i, c.key, c.name)}</td>)}</tr>)}</tbody>
    </table></div>
    <div className="legend" aria-label="What the number styles mean"><span className="v measured">Yours</span><span className="v estimated">Estimate</span>{rack.sizes.length > 0 && <button type="button" className="link" title="Undo brings them back" onClick={() => { set({ ...rack, sizes: [] }); setFocus(null) }}>Clear list</button>}</div>
    {own && at !== null && <div className="sec">
      <div className="ttl"><b>{own.label || own.size}</b><button type="button" className="link" onClick={() => remove(at)}>Remove</button></div>
      <Count label="How many" value={Math.max(1, own.qty ?? 1)} set={v => change(at, { qty: v })} min={1} max={50} />
      {row && cols.map(c => <label className="f" key={c.key} title={c.help}><span>{c.name}{row.dims[c.key]?.s === 'estimated' && <small>Estimate. Measure the tool to replace it</small>}</span><span className="in">{value(at, c.key, c.name)}<span className="u">{unit}</span></span></label>)}
      <div className="pair"><button type="button" className="btn" disabled={at === 0} onClick={() => move(at, -1)}>Move left</button><button type="button" className="btn" disabled={at === rack.sizes.length - 1} onClick={() => move(at, 1)}>Move right</button></div>
    </div>}
  </>
}
