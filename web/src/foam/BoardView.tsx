import { useMemo, useRef, useState, type PointerEvent, type Ref } from 'react'
import type { Board, Foam, FoamItem, FoamTool, Outline, P2, P3 } from '../engine/types.ts'
import { align, around, boxOf, change, retool, shift, turned } from './edit.ts'
import { middle, out, own, path, pieces, shapeOf, sidePath, split, through } from './outline.ts'
import { usePic } from './pics.ts'
import { Stage, type StageRef } from './Stage.tsx'

const place = (i: FoamItem, d: number) => `translate(${i.x} ${d - i.y}) rotate(${-i.turn})${i.flip ? ' scale(-1 1)' : ''}`

/** The tool's own picture, cut to its outline. */
function Picture({ tool, id, dim }: { tool: FoamTool; id: string; dim?: number }) {
  const url = usePic(tool.pic?.id)
  if (!url || !tool.pic) return null
  const [l, f, r, b] = tool.pic.area
  return <><clipPath id={'c' + id}><path d={path(shapeOf(tool), 0)} /></clipPath><image href={url} x={l} y={-b} width={r - l} height={b - f} preserveAspectRatio="none" clipPath={`url(#c${id})`} opacity={dim ?? 1} /></>
}

export function Thumb({ tool }: { tool: FoamTool }) {
  const o = shapeOf(tool), v = useMemo(() => { const xs = o.map(q => q[0]), ys = o.map(q => q[1]), w = Math.max(...xs) - Math.min(...xs) + 24, h = Math.max(...ys) - Math.min(...ys) + 24; return [Math.max(w, 30), Math.max(h, 30)] }, [tool]) // eslint-disable-line
  // Tools lie on their side here, because the list is wider than it is tall.
  return <svg viewBox={`${-v[1] / 2} ${-v[0] / 2} ${v[1]} ${v[0]}`} aria-hidden="true"><g transform="rotate(90)"><path className="shade" d={path(o, 0)} /><Picture tool={tool} id={'t' + tool.id} /></g></svg>
}

/** The foam from above, with everything on it that can be moved. */
export function BoardView(p: { foam: Foam; board: Board | null; sel: string[]; setSel: (ids: string[]) => void; live: (f: Foam | null) => void; done: (f: Foam, tag?: string) => void; edit: string | null; setEdit: (id: string | null) => void; node: number | null; setNode: (n: number | null) => void; stage: Ref<StageRef>; bad: Set<string>; light: boolean }) {
  const { foam, board, sel } = p, D = foam.d
  type Grab = { kind: string; i: number; from: P2; was: Foam; board: Board; next: Foam; pre: string[] }
  const grab = useRef<Grab | null>(null), [lines, setLines] = useState<{ k: 0 | 1; at: number }[]>([]), [net, setNet] = useState<[P2, P2] | null>(null)
  const up2 = (q: P2): P2 => [q[0], D - q[1]], editing = p.edit ? foam.items.find(i => i.id === p.edit) : undefined, shaped = editing && foam.tools.find(t => t.id === editing.tool)

  const down = (s: P2, e: PointerEvent, px: number) => {
    if (!board) return false
    const el = e.target as Element, h = el.closest<SVGElement>('[data-grab]'), at = up2(s), start = (kind: string, i = 0, pre = sel) => { grab.current = { kind, i, from: at, was: foam, board, next: foam, pre }; return true }
    if (h) return start(h.dataset.grab!, +(h.dataset.i ?? 0))
    if (p.edit) return false
    const id = el.closest<SVGElement>('[data-id]')?.dataset.id
    if (id) {
      const more = e.shiftKey || e.ctrlKey || e.metaKey, next = more ? sel.includes(id) ? sel.filter(x => x !== id) : [...sel, id] : sel.includes(id) ? sel : [id]
      p.setSel(next)
      return next.includes(id) ? start('move', 0, next) : true
    }
    if (e.shiftKey) { setNet([s, s]); return start('net') }
    void px
    return false
  }
  const move = (s: P2, e: PointerEvent, px: number) => {
    const g = grab.current; if (!g) return
    const at = up2(s), dx = at[0] - g.from[0], dy = at[1] - g.from[1], show = (f: Foam) => { g.next = f; p.live(f) }
    if (g.kind === 'net') { setNet([up2(g.from), s]); return }
    if (g.kind === 'move') {
      const box = around(g.board, g.pre); if (!box) return
      const to = align(g.was, g.board, g.pre, [box[0] + dx, box[1] + dy, box[2] + dx, box[3] + dy], e.altKey ? 0 : 7 * px)
      setLines(to.lines); show(shift(g.was, g.pre, dx + to.by[0], dy + to.by[1])); return
    }
    if (g.kind === 'turn') {
      const box = around(g.board, g.pre); if (!box) return
      const one = g.pre.length === 1 ? g.was.items.find(i => i.id === g.pre[0]) : undefined, c = one ? [one.x, one.y] : [(box[0] + box[2]) / 2, (box[1] + box[3]) / 2]
      let deg = (Math.atan2(at[1] - c[1], at[0] - c[0]) - Math.atan2(g.from[1] - c[1], g.from[0] - c[0])) * 180 / Math.PI
      const lead = one?.turn ?? 0, near = Math.round((lead + deg) / 15) * 15
      if (!e.altKey && Math.abs(lead + deg - near) < 2.5) deg = near - lead
      show(turned(g.was, g.board, g.pre, deg)); return
    }
    const id = p.edit ?? g.pre[0], i = g.was.items.find(o => o.id === id), t = i && g.was.tools.find(o => o.id === i.tool)
    if (!i || !t) return
    const q = own(i, at), step = (v: number) => Math.max(3, Math.round(v * 2) / 2)
    if (g.kind === 'width' && t.form) show(retool(g.was, t.id, { form: { ...t.form, w: step(Math.abs(q[0]) * 2), ...(t.form.kind === 'round' ? { l: step(Math.abs(q[0]) * 2) } : {}) } }))
    if (g.kind === 'length' && t.form) show(retool(g.was, t.id, { form: { ...t.form, l: step(Math.abs(q[1]) * 2) } }))
    if (g.kind === 'grip') { const l = shapeOf(t), ys = l.map(v => v[1]), lo = Math.min(...ys), hi = Math.max(...ys); show(change(g.was, [id], { grip_at: +Math.max(0, Math.min(1, (q[1] - lo) / (hi - lo || 1))).toFixed(3) })) }
    const o = shapeOf(t), set = (next: Outline) => show(retool(g.was, t.id, { outline: next, form: null }))
    if (g.kind === 'node') set(o.map((v, k): P3 => k === g.i ? [q[0], q[1], v[2]] : v))
    if (g.kind === 'bend') { const b = o[(g.i + 1) % o.length]; set(o.map((v, k): P3 => k === g.i ? [v[0], v[1], through([v[0], v[1]], [b[0], b[1]], q)] : v)) }
  }
  const up = (s: P2, e: PointerEvent, moved: boolean) => {
    const g = grab.current; grab.current = null; setLines([]); setNet(null)
    if (g?.kind === 'net') {
      if (moved && board) { const a = up2(s), l = [Math.min(a[0], g.from[0]), Math.min(a[1], g.from[1]), Math.max(a[0], g.from[0]), Math.max(a[1], g.from[1])]; p.setSel([...board.cuts, ...board.labels].map(c => c.id).filter(id => { const r = boxOf(board, id); return r && r[0] >= l[0] && r[1] >= l[1] && r[2] <= l[2] && r[3] <= l[3] })) }
      return
    }
    if (g && moved) { if (g.next !== g.was) p.done(g.next); else p.live(null); return }
    if (g?.kind === 'node') { p.setNode(g.i); return }
    if (g) return
    if (p.edit) p.setNode(null)
    else if (!e.shiftKey) p.setSel([])
  }
  const double = (s: P2, el: Element) => {
    const h = el.closest<SVGElement>('[data-side]')
    if (h && editing && shaped) { const k = +h.dataset.side!; p.done(retool(foam, shaped.id, { outline: split(shapeOf(shaped), k, own(editing, up2(s))), form: null })); p.setNode(k + 1); return }
    const id = el.closest<SVGElement>('[data-id]')?.dataset.id
    if (id && !p.edit && foam.items.some(i => i.id === id)) { p.setSel([id]); p.setEdit(id) }
  }

  const two = foam.top > 0.05, box = board && !p.edit ? around(board, sel) : null, single = sel.length === 1 && !p.edit ? foam.items.find(i => i.id === sel[0]) : undefined, form = single && foam.tools.find(t => t.id === single.tool)?.form
  const hue = (c: { depth: number; through: boolean }) => c.through ? 'var(--bg)' : two && c.depth >= foam.top - 0.01 ? foam.base_color : foam.top_color
  return <Stage stage={p.stage} size={[foam.w, D]} label="Foam from above" down={down} move={move} up={up} double={double}>{px => <>
    <rect className="foam" width={foam.w} height={D} rx={foam.corner} fill={foam.top_color} />
    {foam.items.map(i => {
      const c = board?.cuts.find(c => c.id === i.id), t = foam.tools.find(t => t.id === i.tool)
      if (!c || !t) return null
      const d = c.loops.map(l => path(l, D)).join('')
      return <g key={i.id} data-id={i.id} className="pocket"><title>{t.name}</title>
        <clipPath id={'p' + i.id}><path d={d} /></clipPath>
        <path d={d} fill={hue(c)} />{!two && !c.through && <path d={d} fill="#fff" opacity={0.07} />}
        {/* The deeper it is, the more shade its walls throw. */}
        <g clipPath={`url(#p${i.id})`}>{!c.through && <path d={d} fill="none" stroke="#000" strokeOpacity={0.3} strokeWidth={Math.min(14, c.depth * 0.32)} />}<g transform={place(i, D)}><Picture tool={t} id={i.id} dim={p.edit === i.id ? 0.75 : 0.95} /></g></g>
        <path d={path(c.tool, D)} className="own" strokeWidth={0.8 * px} />
        <path d={d} className={'rim' + (sel.includes(i.id) ? ' on' : '') + (p.bad.has(i.id) ? ' bad' : '')} strokeWidth={(sel.includes(i.id) || p.bad.has(i.id) ? 2.4 : 1) * px} />
      </g>
    })}
    {board?.labels.map(l => <g key={l.id} data-id={l.id} className="pocket"><rect x={-l.room[2] / 2 - 2} y={-l.room[3] / 2 - 2} width={l.room[2] + 4} height={l.room[3] + 4} transform={`translate(${l.room[0]} ${D - l.room[1]}) rotate(${-l.room[4]})`} fill="transparent" className={sel.includes(l.id) || p.bad.has(l.id) ? 'rim ' + (p.bad.has(l.id) ? 'bad' : 'on') : ''} strokeWidth={1.5 * px} />
      <path d={l.loops.map(o => path(o, D)).join('')} fillRule="evenodd" fill={two && foam.label_depth >= foam.top ? foam.base_color : p.light ? '#0008' : '#fffb'} /></g>)}
    {lines.map(l => <path key={l.k} className="guide" strokeWidth={px} d={l.k ? `M${-foam.w} ${D - l.at}H${foam.w * 2}` : `M${l.at} ${-D}V${D * 2}`} />)}
    {net && <rect className="net" x={Math.min(net[0][0], net[1][0])} y={Math.min(net[0][1], net[1][1])} width={Math.abs(net[0][0] - net[1][0])} height={Math.abs(net[0][1] - net[1][1])} strokeWidth={px} />}
    {box && <g><rect className="box" x={box[0]} y={D - box[3]} width={box[2] - box[0]} height={box[3] - box[1]} strokeWidth={px} />
      {(() => { const x = (box[0] + box[2]) / 2, y = D - box[3], to = y - 26 * px; return <><path className="box" strokeWidth={px} d={`M${x} ${y}V${to}`} /><circle data-grab="turn" className="knob turn" cx={x} cy={to} r={7 * px} strokeWidth={2 * px}><title>Drag to turn. It stops at every 15 degrees. Hold Alt to turn freely</title></circle></> })()}
      {single && single.grip !== 'none' && (() => { const t = foam.tools.find(t => t.id === single.tool)!, ys = shapeOf(t).map(v => v[1]), lo = Math.min(...ys), hi = Math.max(...ys), q = out(single, [0, lo + (hi - lo) * single.grip_at]); return <circle data-grab="grip" className="knob" cx={q[0]} cy={D - q[1]} r={7 * px} strokeWidth={2 * px}><title>Drag the finger notch along the tool</title></circle> })()}
      {single && form && ([['width', [form.w / 2, 0]], ...(form.kind === 'round' ? [] : [['length', [0, form.l / 2]]])] as [string, P2][]).map(([k, v]) => { const q = out(single, v); return <circle key={k} data-grab={k} className="knob" cx={q[0]} cy={D - q[1]} r={6 * px} strokeWidth={2 * px}><title>Drag to change the {k}</title></circle> })}</g>}
    {editing && shaped && (() => {
      const o = shapeOf(shaped), at = (v: P2) => { const q = out(editing, v); return [q[0], D - q[1]] }, all = pieces(o)
      return <g>{all.map(({ a, b, k }, i) => <path key={'s' + i} data-side={i} className="side" strokeWidth={12 * px} transform={place(editing, D)} d={sidePath(a, b, k, 0)}><title>Double-click to add a point</title></path>)}
        {all.map(({ a, b, k }, i) => Math.hypot(a[0] - b[0], a[1] - b[1]) > 26 * px && (() => { const q = at(middle(a, b, k)); return <circle key={'b' + i} data-grab="bend" data-i={i} className="knob bend" cx={q[0]} cy={q[1]} r={4 * px} strokeWidth={1.5 * px}><title>Drag to bend this side</title></circle> })())}
        {o.map((v, i) => { const q = at([v[0], v[1]]); return <g key={'n' + i}><rect data-grab="node" data-i={i} className={'knob' + (p.node === i ? ' on' : '')} x={q[0] - 5 * px} y={q[1] - 5 * px} width={10 * px} height={10 * px} strokeWidth={2 * px}><title>Drag to move. Click, then press Delete to remove</title></rect></g> })}</g>
    })()}
  </>}</Stage>
}
