import { useEffect, useMemo, useRef } from 'react'
import type { Core } from './engine/core.ts'
import { Icon } from './fields.tsx'
import { blocks, newShelf, openShelf, outline, shelves, type Project, type Shelf } from './state.ts'

/** Every drawer in the project, side by side like plates in a slicer. */
export function Drawers({ core, p, set }: { core: Core; p: Project; set: (next: Project) => void }) {
  const strip = useRef<HTMLElement>(null)
  // Keeps the open drawer in sight, clear of the button that stays at the right.
  useEffect(() => {
    const el = strip.current!, on = el.querySelector<HTMLElement>('[aria-pressed=true]')
    if (on) el.scrollLeft = on.offsetLeft - el.offsetLeft - Math.max(0, (el.clientWidth - 100 - on.offsetWidth) / 2)
  }, [p.at])
  return <section ref={strip} className="shelf" aria-label="Drawers in this project">
    {shelves(p).map(s => <Card key={s.id} core={core} p={p} s={s} open={() => { if (s.id !== p.at) set(openShelf(p, s.id)) }} />)}
    <button type="button" className="new" title="Start another drawer, the same size as this one" onClick={() => set(newShelf(p))}><Icon n="plus" s={20} /><span>New drawer</span></button>
  </section>
}

function Card({ core, p, s, open }: { core: Core; p: Project; s: Shelf; open: () => void }) {
  const { width: w, depth: d } = s.drawer, on = s.id === p.at
  const { rects, bad } = useMemo(() => {
    const all = blocks(core, { ...p, drawer: s.drawer, items: s.items })
    let bad = all.length < s.items.length
    try { bad ||= core.plan(s.drawer, all).troubles.length > 0 } catch { bad = true }
    return { rects: all.map(b => ({ r: outline(b), kind: s.items.find(i => i.id === b.id)!.design.kind })), bad }
  }, [core, s.drawer, s.items, p.unit]) // eslint-disable-line
  const n = s.items.length
  return <button type="button" aria-pressed={on} title={on ? `${s.name} is open` : `Open ${s.name}`} onClick={open}>
    <svg viewBox={`-6 -6 ${w + 12} ${d + 12}`} aria-hidden="true"><rect className="box" width={w} height={d} rx="6" />{rects.map(({ r, kind }, i) => <rect key={i} className={kind === 'bin' ? '' : 'rack'} x={r[0] + 2} y={d - r[3] + 2} width={Math.max(1, r[2] - r[0] - 4)} height={Math.max(1, r[3] - r[1] - 4)} rx="4" />)}</svg>
    <span><b>{s.name}</b>{bad ? <Icon n="warn" s={13} /> : <small>{n || 'Empty'}</small>}</span>
  </button>
}
