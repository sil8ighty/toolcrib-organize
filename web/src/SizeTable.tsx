import { Fragment, useEffect, useRef, useState } from 'react'
import type { Rack, ToolSet, Source } from './engine/types.ts'
import { Entry, Section, type Read } from './fields.tsx'
import { fmt, fromSet, gauge, join, measured, ordered, pin, seriesNamed, type RackKind, type ResolvedRow, type Unit } from './state.ts'

const says: Record<Source, string> = {
  measured: 'You entered this', published: 'From the maker’s table', between: 'Scaled between the nearest known sizes',
  held: 'Copied from the nearest known size', estimated: 'Estimate. Measure the tool to replace it',
}

interface Props {
  kind: RackKind; rack: Rack; rows: ResolvedRow[]; flagged: Set<number>; unit: Unit; sets: ToolSet[]; read: Read
  expand: (text: string, system: Unit) => string[]; nominal: (size: string, system: Unit) => number
  set: (r: Rack, tag?: string) => void; focus: number | null; setFocus: (i: number | null) => void
}

export function SizeTable(p: Props) {
  const { kind, rack, rows, unit, read, set } = p, cols = measured(kind, rack), main = cols.filter(c => c.main)
  const [picked, setPicked] = useState<number[]>([]), [anchor, setAnchor] = useState(0)
  const [making, setMaking] = useState(false), [add, setAdd] = useState(''), [error, setError] = useState('')
  useEffect(() => { setPicked([]) }, [kind, rack.sizes.length])
  const live = picked.filter(i => i < rack.sizes.length)
  const pick = (i: number, shift: boolean) => {
    if (shift) { const [a, b] = [Math.min(anchor, i), Math.max(anchor, i)]; setPicked(Array.from({ length: b - a + 1 }, (_, k) => a + k)) }
    else { setPicked(live.includes(i) ? live.filter(x => x !== i) : [...live, i].sort((a, b) => a - b)); setAnchor(i) }
  }
  const more = () => {
    try {
      const sizes = p.expand(add, rack.system).map(size => ({ size, pins: {} }))
      set({ ...rack, sizes: ordered([...rack.sizes, ...sizes], s => p.nominal(s, rack.system)) }); setAdd(''); setError('')
    } catch (e) { setError((e as Error).message) }
  }
  const mine = p.sets.filter(s => s.kind === kind), sel = p.focus !== null ? rows[p.focus] : undefined
  const show = live.length > 1 ? null : sel, groups = kind === 'cutter', qty = (i: number) => Math.max(1, rack.sizes[i]?.qty ?? 1)
  const many = (list: number[], t: string) => set({ ...rack, sizes: rack.sizes.map((s, i) => list.includes(i) ? { ...s, qty: +t } : s) })
  const whole = (t: string) => /^\d+$/.test(t.trim()) && +t >= 1 && +t <= 200
  const sets = <>
    <div className={groups ? 'stack' : 'sec'}>
      <label className="stack"><span className="mut">{kind === 'collet' ? 'Collet series and set' : 'Start from a published set'}</span>
        <select value="" onChange={e => { const s = mine.find(s => s.id === e.target.value); if (s) { set(fromSet(s, rack)); p.setFocus(null) } }}>
          <option value="" disabled>Choose a set</option>{mine.map(s => <option key={s.id} value={s.id}>{s.name} ({s.maker})</option>)}</select></label>
      {kind !== 'collet' && <button type="button" className="btn" aria-expanded={making} onClick={() => setMaking(!making)}>Make a set from first and last</button>}
    </div>
    {making && kind !== 'collet' && <Maker {...p} done={() => setMaking(false)} />}
  </>

  return <>
    {groups ? <Groups {...p} /> : sets}
    <div className="tablebox"><table className={groups ? main.length > 2 ? 'qty tight' : 'qty' : undefined}>
      <thead><tr><th scope="col"><span className="vh">Select</span></th>{groups && <th scope="col" className="q">Qty</th>}<th scope="col" title={kind === 'collet' ? 'What the collet grips' : undefined}>{kind === 'collet' ? 'Grip' : 'Size'}</th><th scope="col">Label</th>{main.map(c => <th key={c.key} scope="col" title={c.help}>{c.short}</th>)}</tr></thead>
      <tbody>{rows.map((r, i) => <tr key={`${i} ${r.size}`} className={(i === p.focus ? 'on' : '') + (p.flagged.has(i) ? ' flag' : '')} onClick={() => p.setFocus(i)}>
        <td><input type="checkbox" aria-label={`Select ${r.size}`} checked={live.includes(i)} onChange={() => {}} onClick={e => { e.stopPropagation(); pick(i, e.shiftKey) }} /></td>
        {groups && <td className="q"><Entry label={`How many ${r.size}`} value={String(qty(i))} parse={whole} onDone={t => many([i], t)} step={up => many([i], String(Math.min(200, Math.max(1, qty(i) + (up ? 1 : -1)))))} /></td>}
        <th scope="row">{r.size}</th>
        <td><Entry text label={`Label for ${r.size}`} value={r.label} parse={t => t.length <= 24} onDone={t => set({ ...rack, sizes: rack.sizes.map((s, k) => k === i ? { ...s, label: !t.trim() || (!groups && t.trim() === s.size) ? null : t.trim() } : s) })} /></td>
        {main.map(c => <td key={c.key}><Value {...p} i={i} k={c.key} name={c.name} r={r} /></td>)}</tr>)}</tbody>
    </table></div>
    <div className="legend" aria-label="What the number styles mean"><span className="v measured">Yours</span><span className="v published">Maker</span><span className="v between">Scaled</span><span className="v estimated">Estimate</span>{groups && rack.sizes.length > 0 && <button type="button" className="link" title="Undo brings them back" onClick={() => { set({ ...rack, sizes: [], title: '' }); p.setFocus(null) }}>Clear list</button>}</div>
    {live.length > 1 && <div className="sec bulk">
      <b>{rows[live[0]].size} to {rows[live.at(-1)!].size}, {live.length} sizes</b>
      {groups && <label className="f"><span>Same quantity</span><span className="in"><Entry label="Same quantity for the selected groups" value="" placeholder={live.every(i => qty(i) === qty(live[0])) ? String(qty(live[0])) : 'varies'} parse={t => !t.trim() || whole(t)} onDone={t => t.trim() && many(live, t)} /></span></label>}
      {main.map(c => <label className="f" key={c.key}><span>Same {c.name.toLowerCase()}</span><span className="in"><Entry label={`Same ${c.name.toLowerCase()} for the selected sizes`} value="" placeholder={live.every(i => rows[i].dims[c.key].v === rows[live[0]].dims[c.key].v) ? fmt(rows[live[0]].dims[c.key].v, unit) : 'varies'} parse={t => !t.trim() || (read(t, unit) ?? 0) > 0} onDone={t => t.trim() && set(pin(rack, live, c.key, read(t, unit)!))} /><span className="u">{unit}</span></span></label>)}
      <div className="pair"><button type="button" className="btn" onClick={() => set({ ...rack, sizes: rack.sizes.map((s, i) => live.includes(i) ? { ...s, pins: {} } : s) })}>Clear values</button><button type="button" className="btn" disabled={!groups && live.length === rows.length} onClick={() => { set({ ...rack, sizes: rack.sizes.filter((_, i) => !live.includes(i)) }); p.setFocus(null) }}>Remove</button></div>
    </div>}
    {show && <div className="sec">
      <div className="ttl"><b>{show.size}{seriesNamed(rack) || gauge(show.size) ? '' : rack.system === 'mm' ? ' mm' : ' in'}</b><button type="button" className="link" disabled={!groups && rows.length < 2} onClick={() => { set({ ...rack, sizes: rack.sizes.filter((_, i) => i !== p.focus) }); p.setFocus(null) }}>Remove</button></div>
      {cols.map(c => <label className="f" key={c.key} title={c.help}><span>{c.name}<small>{says[show.dims[c.key].s]}</small></span><span className="in"><Value {...p} i={p.focus!} k={c.key} name={c.name} r={show} /><span className="u">{unit}</span></span></label>)}
    </div>}
    {groups && <Section title="Use a published set" sum="Drill indexes, end mill sizes">{sets}</Section>}
    {!groups && <form className="sec" onSubmit={e => { e.preventDefault(); if (add.trim()) more() }}>
      <label className="stack"><span className="mut">Add sizes</span><span className="pair"><input type="text" value={add} onChange={e => { setAdd(e.target.value); setError('') }} placeholder={kind === 'collet' && rack.system === 'mm' ? '6.5, 8-10' : rack.system === 'mm' ? '18, 19, 21-24' : '5/8, 3/4 to 1'} /><button className="btn" disabled={!add.trim()}>Add</button></span></label>
      {error && <p role="alert" className="bad">{error}</p>}
    </form>}
  </>
}

/** One measurement. Clearing it hands the value back to the app. */
function Value({ rack, i, k, name, r, unit, read, set }: Props & { i: number; k: string; name: string; r: ResolvedRow }) {
  const c = r.dims[k]
  return <Entry className={'v ' + c.s} label={`${name} of ${r.size}`} title={`${says[c.s]}. ${fmt(c.v, 'mm')} mm, ${fmt(c.v, 'in', 4)} in`} value={fmt(c.v, unit)}
    parse={t => !t.trim() || (read(t, unit) ?? 0) > 0} onDone={t => set(pin(rack, [i], k, t.trim() ? read(t, unit) : null))} />
}

/** "10 end mills, 1/2 in diameter, 3 in long." */
function Groups({ kind, rack, unit, read, expand, nominal, set, setFocus }: Props) {
  const [f, setF] = useState<Record<string, string>>({ qty: '10' }), [error, setError] = useState(''), first = useRef<HTMLInputElement>(null)
  const cases = kind === 'cutter' && rack.hold === 'case' ? measured(kind, rack).filter(c => c.main) : [], inch = unit === 'in'
  const put = (k: string, v: string) => { setError(''); setF(o => ({ ...o, [k]: v })) }, text = (k: string) => (f[k] ?? '').trim()
  const go = () => {
    try {
      const qty = +text('qty')
      if (!/^\d+$/.test(text('qty')) || qty < 1 || qty > 200) return setError('Enter a quantity from 1 to 200.')
      if (!text('size')) return setError('Enter a diameter.')
      if (!text('length')) return setError('Enter the overall length.')
      const pins: Record<string, { v: number }> = {}
      for (const [k, name] of [['length', 'length'], ['shank', 'shank'], ...cases.map(c => [c.key, c.name.toLowerCase()])]) if (text(k)) {
        const v = read(text(k), unit)
        if (!v || v <= 0 || v > 1000) return setError(`"${text(k)}" is not a ${name}.`)
        pins[k] = { v }
      }
      // A new list takes the units on screen. An older one keeps its own, and the size carries its unit.
      const system = rack.sizes.length ? rack.system : unit
      const sizes = expand(text('size'), unit).map(s => system === unit || gauge(s) || s.includes('/') || /[a-z"]$/i.test(s) ? s : inch ? s + '"' : s + 'mm')
      const next = join({ ...rack, system }, sizes.map(size => ({ size, qty, pins: { shank: { v: nominal(size, system) }, ...pins } })), s => nominal(s, system))
      set(next); setFocus(null); setF(o => ({ ...o, size: '', shank: '' })); first.current?.focus()
    } catch (e) { setError((e as Error).message) }
  }
  const cell = (k: string, name: string, ph: string, title: string) => <label key={k} title={title}><span>{name}</span><input ref={k === 'size' ? first : undefined} type="text" inputMode={k === 'qty' ? 'numeric' : 'text'} aria-label={name} autoComplete="off" spellCheck={false} placeholder={ph} value={f[k] ?? ''} onChange={e => put(k, e.target.value)} /></label>
  return <form className="sec group" onSubmit={e => { e.preventDefault(); go() }}>
    <span className="mut">Add a group of the same cutter, in {inch ? 'inches' : 'mm'}</span>
    <div className="four">
      {cell('qty', 'Qty', '10', 'How many of them')}
      {cell('size', 'Diameter', inch ? '1/2' : '12', 'Cutting diameter. Drills can be #7 or F. A list such as 1/4, 3/8 adds that many of each')}
      {cell('length', 'Length', inch ? '3' : '75', 'Overall length')}
      {cell('shank', 'Shank', 'Same', 'Leave empty when the shank is as thick as the cutter')}
      {cases.map(c => cell(c.key, c.name, 'Estimate', c.help))}
    </div>
    {error && <p role="alert" className="bad">{error}</p>}
    <button className="btn p">Add group</button>
  </form>
}

/** "First size is 10 mm at .375, last is 17 mm at .455." */
function Maker({ kind, rack, unit, read, expand, nominal, set, setFocus, done }: Props & { done: () => void }) {
  const cols = measured(kind, rack).filter(c => c.main)
  const [system, setSystem] = useState<Unit>(rack.system), [step, setStep] = useState(''), [error, setError] = useState('')
  const [ends, setEnds] = useState<[Record<string, string>, Record<string, string>]>([{}, {}])
  const put = (e: 0 | 1, k: string, v: string) => { setError(''); setEnds(x => { const n: typeof x = [{ ...x[0] }, { ...x[1] }]; n[e][k] = v; return n }) }
  const make = () => {
    const [a, b] = ends.map(e => (e.size ?? '').trim())
    if (!a || !b) return setError('Enter the first and last size.')
    try {
      const sizes = expand(`${a} to ${b}${step.trim() ? ` by ${step}` : ''}`, system).map(size => ({ size, pins: {} as Record<string, { v: number }> }))
      if (sizes.length < 2) return setError('The first and last size are the same.')
      for (const c of cols) for (const [e, row] of [[0, sizes[0]], [1, sizes.at(-1)!]] as const) {
        const t = (ends[e][c.key] ?? '').trim()
        if (!t) continue
        const v = read(t, unit)
        if (!v || v <= 0) return setError(`"${t}" is not a measurement.`)
        row.pins[c.key] = { v }
      }
      set({ ...rack, system, sizes: ordered(sizes, s => nominal(s, system), kind === 'cutter') }); setFocus(null); done()
    } catch (e) { setError((e as Error).message) }
  }
  const cell = (e: 0 | 1, k: string, label: string, ph = '') => <input type="text" aria-label={`${label}, ${e ? 'last' : 'first'} size`} placeholder={ph} value={ends[e][k] ?? ''} onChange={x => put(e, k, x.target.value)} />
  return <form className="sec maker" onSubmit={e => { e.preventDefault(); make() }}>
    <div className="seg" role="group" aria-label="Sizes are in">{(['mm', 'in'] as const).map(u => <button type="button" key={u} aria-pressed={system === u} onClick={() => setSystem(u)}>{u === 'mm' ? 'Metric sizes' : 'Inch sizes'}</button>)}</div>
    <div className="ends"><span /><b>First</b><b>Last</b>
      <span>Size</span>{cell(0, 'size', 'Size', system === 'mm' ? '10' : '3/8')}{cell(1, 'size', 'Size', system === 'mm' ? '17' : '3/4')}
      {cols.map(c => <Fragment key={c.key}><span title={c.help}>{c.short}, {unit}</span>{cell(0, c.key, c.name, 'optional')}{cell(1, c.key, c.name, 'optional')}</Fragment>)}
      <span>Step</span><input type="text" aria-label="Step between sizes" placeholder={system === 'mm' ? '1' : '1/16'} value={step} onChange={e => setStep(e.target.value)} /><span />
    </div>
    {error && <p role="alert" className="bad">{error}</p>}
    <div className="pair"><button className="btn p">Make set</button><button type="button" className="btn" onClick={done}>Cancel</button></div>
    <p className="mut sm">Sizes in between are scaled for you. Afterwards you can type over any of them, and the rest adjust.</p>
  </form>
}
