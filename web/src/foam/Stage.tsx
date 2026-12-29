import { useEffect, useImperativeHandle, useLayoutEffect, useRef, useState, type PointerEvent as Press, type ReactNode, type Ref } from 'react'
import type { P2, Rect } from '../engine/types.ts'

export interface StageRef { at(e: { clientX: number; clientY: number }): P2; holds(e: { clientX: number; clientY: number }): boolean; fit(to?: Rect): void; zoom(by: number): void }

/** What is really under the pointer. A held pointer always reports the drawing itself. */
export const under = (e: { clientX: number; clientY: number }) => document.elementFromPoint(e.clientX, e.clientY) ?? document.body

/** A flat drawing that can be moved and zoomed. Its units are whatever is drawn in it, with y down.
 * `down` says whether the drag belongs to something. If not, it moves the picture. */
export function Stage(p: { size: P2; label: string; cursor?: string; stage: Ref<StageRef>; down?: (at: P2, e: Press<SVGSVGElement>, px: number) => boolean; move?: (at: P2, e: Press<SVGSVGElement>, px: number) => void; up?: (at: P2, e: Press<SVGSVGElement>, moved: boolean) => void; double?: (at: P2, target: Element, px: number) => void; children: (px: number) => ReactNode }) {
  const svg = useRef<SVGSVGElement>(null), [box, setBox] = useState<P2>([800, 600]), [v, setV] = useState<{ c: P2; px: number } | null>(null), held = useRef(false)
  const [w, h] = p.size, whole = (to: Rect = [0, 0, w, h]) => ({ c: [(to[0] + to[2]) / 2, (to[1] + to[3]) / 2] as P2, px: Math.max((to[2] - to[0]) / Math.max(80, box[0] - 70), (to[3] - to[1]) / Math.max(80, box[1] - 130)) || 1 })
  // Until it is moved, the drawing always fits.
  const now = v ?? whole(), live = useRef(now); live.current = now
  const at = (e: { clientX: number; clientY: number }): P2 => { const r = svg.current!.getBoundingClientRect(), n = live.current; return [n.c[0] + (e.clientX - r.left - r.width / 2) * n.px, n.c[1] + (e.clientY - r.top - r.height / 2) * n.px] }
  const most = whole().px * 3, near = (about: P2, by: number) => { const n = live.current, px = Math.min(most, Math.max(whole().px / 60, n.px * by)), k = px / n.px; setV({ px, c: [about[0] + (n.c[0] - about[0]) * k, about[1] + (n.c[1] - about[1]) * k] }) }
  useImperativeHandle(p.stage, () => ({ at, holds: e => { const r = svg.current!.getBoundingClientRect(); return e.clientX > r.left && e.clientX < r.right && e.clientY > r.top && e.clientY < r.bottom }, fit: to => setV(to ? whole(to) : null), zoom: by => near(live.current.c, by) }))
  useLayoutEffect(() => { const el = svg.current!, o = new ResizeObserver(() => { if (el.clientWidth) setBox([el.clientWidth, el.clientHeight]) }); o.observe(el); return () => o.disconnect() }, [])
  // React listens to the wheel passively, which can't stop the page from scrolling.
  const wheel = useRef((_: WheelEvent) => {}); wheel.current = e => { e.preventDefault(); near(at(e), Math.exp(Math.max(-60, Math.min(60, e.deltaY)) * (e.ctrlKey ? 0.012 : 0.004))) }
  useEffect(() => { const el = svg.current!, f = (e: WheelEvent) => wheel.current(e); el.addEventListener('wheel', f, { passive: false }); return () => el.removeEventListener('wheel', f) }, [])

  const drag = useRef<{ own: boolean; from: P2; screen: P2; moved: boolean; start: typeof now } | null>(null), fingers = useRef(new Map<number, P2>()), pinch = useRef(0)
  const down = (e: Press<SVGSVGElement>) => {
    fingers.current.set(e.pointerId, [e.clientX, e.clientY])
    if (fingers.current.size === 2) { const [a, b] = [...fingers.current.values()]; pinch.current = Math.hypot(a[0] - b[0], a[1] - b[1]); if (drag.current?.own) p.up?.(at(e), e, false); drag.current = null; return }
    if (e.button > 1) return
    svg.current!.setPointerCapture(e.pointerId)
    const q = at(e); held.current = true
    drag.current = { own: e.button === 0 && !!p.down?.(q, e, now.px), from: q, screen: [e.clientX, e.clientY], moved: false, start: now }
  }
  const move = (e: Press<SVGSVGElement>) => {
    if (fingers.current.has(e.pointerId)) fingers.current.set(e.pointerId, [e.clientX, e.clientY])
    if (fingers.current.size === 2) { const [a, b] = [...fingers.current.values()], l = Math.hypot(a[0] - b[0], a[1] - b[1]); if (pinch.current && l) near(at({ clientX: (a[0] + b[0]) / 2, clientY: (a[1] + b[1]) / 2 }), pinch.current / l); pinch.current = l; return }
    const d = drag.current
    if (!d) return
    if (!d.moved && Math.hypot(e.clientX - d.screen[0], e.clientY - d.screen[1]) < 4) return
    d.moved = true
    if (d.own) p.move?.(at(e), e, now.px)
    else setV({ px: d.start.px, c: [d.start.c[0] - (e.clientX - d.screen[0]) * d.start.px, d.start.c[1] - (e.clientY - d.screen[1]) * d.start.px] })
  }
  const up = (e: Press<SVGSVGElement>) => {
    fingers.current.delete(e.pointerId); held.current = false
    const d = drag.current; drag.current = null
    if (d && (d.own || !d.moved)) p.up?.(at(e), e, d.moved)
  }
  const vw = box[0] * now.px, vh = box[1] * now.px
  return <svg ref={svg} className="stage" role="application" aria-label={p.label} style={{ cursor: p.cursor }} viewBox={`${now.c[0] - vw / 2} ${now.c[1] - vh / 2} ${vw} ${vh}`} onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={up}
    onDoubleClick={e => p.double?.(at(e), under(e), now.px)}>{p.children(now.px)}</svg>
}
