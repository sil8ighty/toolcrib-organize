import { useContext, useEffect, useState } from 'react'
import type { Rack, Samples } from './engine/types.ts'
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

/** Things that go by name: hand tools, and the slots of a slanted rack. */
export function ThingTable({ kind, rack, rows, flagged, unit, read, set, focus, setFocus }: Props) {
  const { forms } = useContext(Looks), hand = kind === 'hand', cols = measured(kind, rack), main = cols.filter(c => c.main), [many, setMany] = useState(1)
  useEffect(() => { setMany(1) }, [kind])
  const at = focus !== null && focus < rack.sizes.length ? focus : null, own = at !== null ? rack.sizes[at] : null, row = at !== null ? rows[at] : undefined
  const add = (sizes: Rack['sizes']) => { set({ ...rack, sizes: [...rack.sizes, ...sizes] }); setFocus(rack.sizes.length) }
  const change = (i: number, v: Partial<Rack['sizes'][number]>, tag?: string) => set({ ...rack, sizes: rack.sizes.map((s, k) => k === i ? { ...s, ...v } : s) }, tag)
  const move = (i: number, by: number) => { const l = [...rack.sizes]; [l[i], l[i + by]] = [l[i + by], l[i]]; set({ ...rack, sizes: l }); setFocus(i + by) }
  const remove = (i: number) => { set({ ...rack, sizes: rack.sizes.filter((_, k) => k !== i) }); setFocus(null) }
  const value = (i: number, k: string, name: string) => { const c = rows[i]?.dims[k]; return c && <Entry className={'v ' + c.s} label={`${name} of ${rack.sizes[i].size}`} value={fmt(c.v, unit)} parse={t => !t.trim() || (read(t, unit) ?? 0) > 0} onDone={t => set(pin(rack, [i], k, t.trim() ? read(t, unit) : null))} /> }
  const wide = rack.sizes.at(-1)?.pins.width?.v ?? 20
  return <>
    {hand ? [...new Set(forms.map(f => f.group))].map(g => <Section key={g} title={g} open={g === 'Screwdrivers' || rack.sizes.some(s => forms.find(f => f.id === s.form)?.group === g)} sum="Press to add">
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
