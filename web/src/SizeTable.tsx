import { Fragment, useEffect, useRef, useState } from 'react'
import type { Rack, ToolSet, Source } from './engine/types.ts'
import { Entry, Section, type Read } from './fields.tsx'
import { fmt, fromSet, gauge, join, measured, ordered, pin, published, reach, scale, seriesNamed, type RackKind, type ResolvedRow, type Unit } from './state.ts'

const says: Record<Source, string> = {
  measured: 'You entered this', published: 'From the maker’s table', between: 'Scaled between the nearest known sizes',
  held: 'Copied from the nearest known size', estimated: 'Estimate. Measure the tool to replace it',
}

interface Props {
  kind: RackKind; rack: Rack; rows: ResolvedRow[]; flagged: Set<number>; unit: Unit; sets: ToolSet[]; read: Read
  expand: (text: string, system: Unit) => string[]; nominal: (size: string, system: Unit) => number
  /** The holder with as many of row `i` as its size takes, or why not. */
  fill: (next: Rack, i: number) => { rack: Rack; n: number; full: boolean } | string
  set: (r: Rack, tag?: string) => void; focus: number | null; setFocus: (i: number | null) => void
}

export function SizeTable(p: Props) {
  const { kind, rack, rows, unit, read, set } = p, cols = measured(kind, rack), main = cols.filter(c => c.main)
  const [picked, setPicked] = useState<number[]>([]), [anchor, setAnchor] = useState(0)
  const [making, setMaking] = useState(false), [add, setAdd] = useState(''), [error, setError] = useState(''), [filled, setFilled] = useState<{ rack: Rack; t: string; ok: boolean } | null>(null)
  useEffect(() => { setPicked([]) }, [kind, rack.sizes.length])
  const live = picked.filter(i => i < rack.sizes.length)
  const pick = (i: number, shift: boolean) => {
    if (shift) { const [a, b] = [Math.min(anchor, i), Math.max(anchor, i)]; setPicked(Array.from({ length: b - a + 1 }, (_, k) => a + k)) }
    else { setPicked(live.includes(i) ? live.filter(x => x !== i) : [...live, i].sort((a, b) => a - b)); setAnchor(i) }
  }
  const more = () => {
    try {
      const sizes = published(kind, rack, p.sets, p.expand(add, rack.system))
      set({ ...rack, sizes: ordered([...rack.sizes, ...sizes], s => p.nominal(s, rack.system)) }); setAdd(''); setError('')
    } catch (e) { setError((e as Error).message) }
  }
  const mine = p.sets.filter(s => s.kind === kind), sel = p.focus !== null ? rows[p.focus] : undefined
  const show = live.length > 1 ? null : sel, groups = kind === 'cutter', qty = (i: number) => Math.max(1, rack.sizes[i]?.qty ?? 1)
  const many = (list: number[], t: string) => set({ ...rack, sizes: rack.sizes.map((s, i) => list.includes(i) ? { ...s, qty: +t } : s) })
  const whole = (t: string) => /^\d+$/.test(t.trim()) && +t >= 1 && +t <= 200
  // With one group there is nothing to pick.
  const only = groups && live.length < 2 ? p.focus ?? (rows.length === 1 ? 0 : null) : null
  const fillRow = (i: number, next = rack) => {
    const r = p.fill(next, i)
    if (typeof r === 'string') { setFilled({ rack, t: r, ok: false }); return false }
    set(r.rack); setFilled({ rack: r.rack, ok: true, t: `${r.n} of ${next.sizes[i].size} fit${r.full ? '. One organizer holds up to 200 tools' : ` with ${fmt(next.gap, unit)} ${unit} between them. A smaller ${next.hold === 'stand' ? '“Space between holes”' : '“Divider width”'} may fit more`}.` })
    return true
  }
  // It goes away with the next change to the holder.
  const told = filled && JSON.stringify(filled.rack) === JSON.stringify(rack) ? filled : null
  const sets = <>
    <div className={groups ? 'stack' : 'sec'}>
      <label className="stack"><span className="mut">{kind === 'collet' ? 'Collet series and set' : 'Start from a published set'}</span>
        <select value="" onChange={e => { const s = mine.find(s => s.id === e.target.value); if (s) { set(fromSet(s, rack)); p.setFocus(null) } }}>
          <option value="" disabled>Choose a set</option>{mine.map(s => <option key={s.id} value={s.id}>{s.name} ({s.maker})</option>)}</select></label>
      {kind !== 'collet' && <button type="button" className="btn" aria-expanded={making} onClick={() => setMaking(!making)}>Start a new set from first and last</button>}
    </div>
    {making && kind !== 'collet' && <Maker {...p} done={() => setMaking(false)} />}
  </>

  return <>
    {groups ? <Groups {...p} fillRow={fillRow} /> : sets}
    {(kind === 'socket' || kind === 'wrench') && <Section title="Choose your sizes" open sum={`${rack.sizes.length} chosen`}><Chooser {...p} /></Section>}
    {(kind === 'socket' || kind === 'wrench') && rows.length > 1 && <Section title="Scale first to last" open sum={`${rows[0].size} to ${rows.at(-1)!.size}`}><Scaler {...p} /></Section>}
    <div className="tablebox"><table className={groups ? (main.length > 2 ? 'qty tight' : 'qty') + (rack.sizes.some(s => s.size.length > 5) ? ' long' : '') : undefined}>
      <thead><tr><th scope="col"><span className="vh">Select</span></th>{groups && <th scope="col" className="q">Qty</th>}<th scope="col" title={kind === 'collet' ? 'What the collet grips' : undefined}>{kind === 'collet' ? 'Grip' : 'Size'}</th><th scope="col">Label</th>{main.map(c => <th key={c.key} scope="col" title={c.help}>{c.short}</th>)}</tr></thead>
      <tbody>{rows.map((r, i) => <tr key={`${i} ${r.size}`} className={(i === p.focus ? 'on' : '') + (p.flagged.has(i) ? ' flag' : '')} onClick={() => p.setFocus(i)}>
        <td><input type="checkbox" aria-label={`Select ${r.size}`} checked={live.includes(i)} onChange={() => {}} onClick={e => { e.stopPropagation(); pick(i, e.shiftKey) }} /></td>
        {groups && <td className="q"><Entry label={`How many ${r.size}`} value={String(qty(i))} parse={whole} onDone={t => many([i], t)} step={up => many([i], String(Math.min(200, Math.max(1, qty(i) + (up ? 1 : -1)))))} /></td>}
        <th scope="row">{r.size}{!groups && qty(i) > 1 && <span className="mut"> ×{qty(i)}</span>}</th>
        <td><Entry text label={`Label for ${r.size}`} value={r.label} parse={t => t.length <= 24} onDone={t => set({ ...rack, sizes: rack.sizes.map((s, k) => k === i ? { ...s, label: !t.trim() || (!groups && t.trim() === s.size) ? null : t.trim() } : s) })} /></td>
        {main.map(c => <td key={c.key}><Value {...p} i={i} k={c.key} name={c.name} r={r} /></td>)}</tr>)}</tbody>
    </table></div>
    <div className="legend" aria-label="What the number styles mean"><span className="v measured">Yours</span><span className="v published">Maker</span><span className="v between">Scaled</span><span className="v estimated">Estimate</span>{groups && rack.sizes.length > 0 && <button type="button" className="link" title="Undo brings them back" onClick={() => { set({ ...rack, sizes: [], title: '' }); p.setFocus(null) }}>Clear list</button>}</div>
    {groups && (only !== null && rows[only] || told) && <div className="sec">
      {only !== null && rows[only] && <button type="button" className="btn" title="As many as go in this holder without changing its size" onClick={() => fillRow(only)}>Fit max of {rows[only].size}</button>}
      {told && <p role={told.ok ? 'status' : 'alert'} className={told.ok ? 'mut sm' : 'bad'}>{told.t}</p>}
    </div>}
    {live.length > 1 && <div className="sec bulk">
      <b>{rows[live[0]].size} to {rows[live.at(-1)!].size}, {live.length} sizes</b>
      {<label className="f"><span>Same quantity</span><span className="in"><Entry label="Same quantity for the selected sizes" value="" placeholder={live.every(i => qty(i) === qty(live[0])) ? String(qty(live[0])) : 'varies'} parse={t => !t.trim() || whole(t)} onDone={t => t.trim() && many(live, t)} /></span></label>}
      {main.map(c => <label className="f" key={c.key}><span>Same {c.name.toLowerCase()}</span><span className="in"><Entry label={`Same ${c.name.toLowerCase()} for the selected sizes`} value="" placeholder={live.every(i => rows[i].dims[c.key].v === rows[live[0]].dims[c.key].v) ? fmt(rows[live[0]].dims[c.key].v, unit) : 'varies'} parse={t => !t.trim() || (read(t, unit) ?? 0) > 0} onDone={t => t.trim() && set(pin(rack, live, c.key, read(t, unit)!))} /><span className="u">{unit}</span></span></label>)}
      <div className="pair"><button type="button" className="btn" onClick={() => set({ ...rack, sizes: rack.sizes.map((s, i) => live.includes(i) ? { ...s, pins: {} } : s) })}>Clear values</button><button type="button" className="btn" disabled={!groups && live.length === rows.length} onClick={() => { set({ ...rack, sizes: rack.sizes.filter((_, i) => !live.includes(i)) }); p.setFocus(null) }}>Remove</button></div>
    </div>}
    {show && <div className="sec">
      <div className="ttl"><b>{show.size}{seriesNamed(rack) || gauge(show.size) ? '' : rack.system === 'mm' ? ' mm' : ' in'}</b><button type="button" className="link" disabled={!groups && rows.length < 2} onClick={() => { set({ ...rack, sizes: rack.sizes.filter((_, i) => i !== p.focus) }); p.setFocus(null) }}>Remove</button></div>
      {!groups && <label className="f"><span>How many</span><span className="in"><Entry label={`How many ${show.size}`} value={String(qty(p.focus!))} parse={whole} onDone={t => many([p.focus!], t)} step={up => many([p.focus!], String(Math.min(200, Math.max(1, qty(p.focus!) + (up ? 1 : -1)))))} /></span></label>}
      {cols.map(c => <label className="f" key={c.key} title={c.help}><span>{c.name}<small>{says[show.dims[c.key].s]}</small></span><span className="in"><Value {...p} i={p.focus!} k={c.key} name={c.name} r={show} /><span className="u">{unit}</span></span></label>)}
    </div>}
    {groups && <Section title="Use a published set" sum="Drill indexes, end mill sizes">{sets}</Section>}
    {!groups && <form className="sec" onSubmit={e => { e.preventDefault(); if (add.trim()) more() }}>
      <label className="stack"><span className="mut">Add sizes</span><span className="pair"><input type="text" value={add} onChange={e => { setAdd(e.target.value); setError('') }} placeholder={kind === 'collet' && rack.system === 'mm' ? '6.5, 8-10' : rack.system === 'mm' ? '18, 19, 21-24' : '5/8, 3/4 to 1'} /><button className="btn" disabled={!add.trim()}>Add</button></span></label>
      {error && <p role="alert" className="bad">{error}</p>}
    </form>}
  </>
}

const metric = '4 4.5 5 5.5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36'.split(' ')
const inch = '5/32 3/16 7/32 1/4 9/32 5/16 11/32 3/8 7/16 1/2 9/16 5/8 11/16 3/4 13/16 7/8 15/16 1 1-1/16 1-1/8 1-3/16 1-1/4 1-5/16 1-3/8 1-7/16 1-1/2'.split(' ')

/** Every common size as a button. Press one to put it in the holder or take it out. */
function Chooser({ kind, rack, nominal, set, setFocus, sets }: Props) {
  const last = useRef<string | null>(null), at = (s: string) => nominal(s, rack.system)
  const have = rack.sizes.map(r => at(r.size)), on = (s: string) => have.some(v => Math.abs(v - at(s)) < 0.001)
  const list = [...(rack.system === 'mm' ? metric : inch)]
  for (const r of rack.sizes) if (!list.some(s => Math.abs(at(s) - at(r.size)) < 0.001)) list.push(r.size)
  list.sort((a, b) => at(a) - at(b))
  const put = (sizes: string[], add: boolean) => {
    const near = (r: { size: string }) => sizes.some(s => Math.abs(at(s) - at(r.size)) < 0.001)
    const next = add ? ordered([...rack.sizes, ...published(kind, rack, sets, sizes.filter(s => !on(s)))], at) : rack.sizes.filter(r => !near(r))
    if (next.length) { set({ ...rack, sizes: next }); setFocus(null) }
  }
  const press = (s: string, shift: boolean) => {
    const a = list.indexOf(last.current ?? s), b = list.indexOf(s)
    put(shift && a >= 0 ? list.slice(Math.min(a, b), Math.max(a, b) + 1) : [s], !on(s)); last.current = s
  }
  // Going over to the other system starts from a maker's set, so its sizes are real.
  const swap = (system: Unit) => {
    if (system === rack.system) return
    const s = sets.find(s => s.kind === kind && s.system === system && (kind !== 'socket' || s.drive === rack.drive)) ?? sets.find(s => s.kind === kind && s.system === system)
    if (s) { last.current = null; set({ ...fromSet(s, rack), ends: rack.ends }); setFocus(null) }
  }
  const inside = list.filter(s => at(s) > Math.min(...have) && at(s) < Math.max(...have) && !on(s) && (rack.system === 'in' || Number.isInteger(+s)))
  return <>
    <div className="seg" role="group" aria-label="Sizes are in">{(['mm', 'in'] as const).map(u => <button type="button" key={u} aria-pressed={rack.system === u} onClick={() => swap(u)}>{u === 'mm' ? 'Metric' : 'Inch'}</button>)}</div>
    <div className={'chips' + (rack.system === 'in' ? ' wide' : '')} role="group" aria-label="Sizes in the holder">{list.map(s => <button type="button" key={s} aria-pressed={on(s)} disabled={on(s) && rack.sizes.length === 1} onClick={e => press(s, e.shiftKey)}>{s}</button>)}</div>
    {inside.length > 0 && <button type="button" className="btn" title={inside.join(', ')} onClick={() => put(inside, true)}>Fill in the {inside.length === 1 ? 'skipped size' : `${inside.length} skipped sizes`}</button>}
    <p className="mut sm">Press a size to add it or leave it out. Hold Shift to do a run of them. Any other size can be typed under the list.</p>
  </>
}

/** The first and last size side by side. Changing either end scales the list between them. */
function Scaler({ kind, rack, rows, unit, read, expand, nominal, set, setFocus, sets }: Props) {
  const [error, setError] = useState(''), cols = measured(kind, rack).filter(c => c.main), last = rows.length - 1
  const size = (t: string) => { try { return nominal(t.trim(), rack.system) > 0 } catch { return false } }
  const to = (e: 0 | 1, t: string) => {
    try { set(reach(rack, rows, e, t.trim(), s => nominal(s, rack.system), t => expand(t, rack.system), s => published(kind, rack, sets, s))); setFocus(null); setError('') } catch (x) { setError((x as Error).message) }
  }
  const ends = [0, 1] as const, called = ['First', 'Last']
  return <>
    <div className="ends"><span /><b>First</b><b>Last</b>
      <span>Size</span>{ends.map(e => <span className="in" key={e}><Entry text label={`${called[e]} size`} title="Type another size to make the list longer or shorter" value={rows[e * last].size} parse={size} onDone={t => to(e, t)} /></span>)}
      {cols.map(c => <Fragment key={c.key}><span title={c.help}>{c.short}, {unit}</span>{ends.map(e => { const cell = rows[e * last].dims[c.key]
        return <span className="in" key={e}><Entry className={'v ' + cell.s} label={`${c.name}, ${called[e].toLowerCase()} size`} title={says[cell.s]} value={fmt(cell.v, unit)} parse={t => !t.trim() || (read(t, unit) ?? 0) > 0} onDone={t => set(scale(kind, rack, c.key, e, t.trim() ? read(t, unit) : null))} /></span> })}</Fragment>)}
    </div>
    {error && <p role="alert" className="bad">{error}</p>}
    <p className="mut sm">Sizes between scale evenly. Ones you measured stay. For a run of equal sizes, tick them in the list and type one number.</p>
  </>
}

/** One measurement. Clearing it hands the value back to the app. */
function Value({ rack, i, k, name, r, unit, read, set }: Props & { i: number; k: string; name: string; r: ResolvedRow }) {
  const c = r.dims[k]
  return <Entry className={'v ' + c.s} label={`${name} of ${r.size}`} title={`${says[c.s]}. ${fmt(c.v, 'mm')} mm, ${fmt(c.v, 'in', 4)} in`} value={fmt(c.v, unit)}
    parse={t => !t.trim() || (read(t, unit) ?? 0) > 0} onDone={t => set(pin(rack, [i], k, t.trim() ? read(t, unit) : null))} />
}

/** "10 end mills, 1/2 in diameter, 3 in long." */
function Groups({ kind, rack, unit, read, expand, nominal, set, setFocus, fillRow }: Props & { fillRow: (i: number, next: Rack) => boolean }) {
  const [f, setF] = useState<Record<string, string>>({ qty: '10' }), [error, setError] = useState(''), first = useRef<HTMLInputElement>(null)
  const cases = kind === 'cutter' && rack.hold === 'case' ? measured(kind, rack).filter(c => c.main) : [], inch = unit === 'in'
  const put = (k: string, v: string) => { setError(''); setF(o => ({ ...o, [k]: v })) }, text = (k: string) => (f[k] ?? '').trim()
  const go = (max = false) => {
    try {
      const qty = max ? 2 : +text('qty')
      if (!max && !/^\d+$/.test(text('qty')) || qty < 1 || qty > 200) return setError('Enter a quantity from 1 to 200.')
      if (!text('size')) return setError(rack.cutter === 'tap' ? 'Enter a thread, such as M6 or 1/4-20.' : 'Enter a diameter.')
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
      const next = join({ ...rack, system }, sizes.map(size => ({ size, qty, pins: { ...(rack.cutter === 'tap' ? {} : { shank: { v: nominal(size, system) } }), ...pins } })), s => nominal(s, system))
      if (max) {
        if (sizes.length > 1) return setError('Fit max takes one diameter at a time.')
        if (!fillRow(next.sizes.findIndex(s => !rack.sizes.includes(s)), next)) return
      } else set(next)
      setFocus(null); setF(o => ({ ...o, size: '', shank: '' })); first.current?.focus()
    } catch (e) { setError((e as Error).message) }
  }
  const cell = (k: string, name: string, ph: string, title: string) => <label key={k} title={title}><span>{name}</span><input ref={k === 'size' ? first : undefined} type="text" inputMode={k === 'qty' ? 'numeric' : 'text'} aria-label={name} autoComplete="off" spellCheck={false} placeholder={ph} value={f[k] ?? ''} onChange={e => put(k, e.target.value)} /></label>
  return <form className="sec group" onSubmit={e => { e.preventDefault(); go() }}>
    <span className="mut">Add a group of the same cutter, in {inch ? 'inches' : 'mm'}</span>
    <div className="four">
      {cell('qty', 'Qty', '10', 'How many of them')}
      {cell('size', rack.cutter === 'tap' ? 'Thread' : 'Diameter', rack.cutter === 'tap' ? inch ? '1/4-20' : 'M6' : inch ? '1/2' : '12', rack.cutter === 'tap' ? 'Such as M6, M10x1.25, 1/4-20 or #10-32. A list adds that many of each' : 'Cutting diameter. Drills can be #7 or F. A list such as 1/4, 3/8 adds that many of each')}
      {cell('length', 'Length', inch ? '3' : '75', 'Overall length')}
      {cell('shank', 'Shank', rack.cutter === 'tap' ? 'Estimate' : 'Same', rack.cutter === 'tap' ? 'Leave empty to estimate it. Tap shanks are often thicker than the thread' : 'Leave empty when the shank is as thick as the cutter')}
      {cases.map(c => cell(c.key, c.name, 'Estimate', c.help))}
    </div>
    {error && <p role="alert" className="bad">{error}</p>}
    <div className="pair even"><button className="btn p">Add group</button><button type="button" className="btn" title="Ignores the quantity and adds as many as go in this holder without changing its size" onClick={() => go(true)}>Fit max</button></div>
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
