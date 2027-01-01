import * as T from 'three'
import { OrbitControls } from 'three/addons/controls/OrbitControls.js'
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js'
import type { MeshData, Motion, P2, P3, Rect, Shown, Zone } from './engine/types.ts'

/** Says what color a section has, if it has one. */
export type Paint = (s: { zone?: Zone }) => string | undefined

export interface ViewOptions { tools: boolean; edges: boolean; section: boolean; sizes: boolean }
export interface Pose { x: number; y: number; z: number; turn: number; w: number; d: number }
/** A design standing in the drawer. Only organizers with an id can be moved. */
export interface Stood { id?: string; shown: Shown[]; pose: Pose; h?: number; paint?: Paint }
/** A box standing in for a bin while it is drawn or resized. The first is the one in hand. */
export interface Ghost {
  id?: string; rect: Rect; z: number; h: number; ok: boolean; text?: string
  /** The real shape stays up instead of a box. */
  real?: boolean
  /** Only the outline, for a drawer. */
  open?: boolean
}
export type Sides = [boolean, boolean, boolean, boolean]
/** The id of a design shown on its own. */
export const ALONE = '*'
interface Frame { rect: Rect; z: number; lift: boolean }
type Look = 'iso' | 'top' | 'front' | 'bottom'

/** The 3D view. Draws only when something changes. */
export class Viewport {
  #gl: T.WebGLRenderer
  #scene = new T.Scene()
  #cam = new T.PerspectiveCamera(32, 1, 1, 8000)
  #orbit: OrbitControls
  #group = new T.Group()
  #tags: HTMLElement[]
  #size: P3 = [100, 100, 50]
  #opt: ViewOptions = { tools: true, edges: true, section: false, sizes: true }
  #clip = new T.Plane(new T.Vector3(-1, 0, 0), 0)
  #dark = true
  #row: number | null = null
  #id: string | null = null
  #bad = new Set<string>()
  #due = false
  #framed: Look | null = null
  /** Shared by every copy of a design, and freed when no longer shown. */
  #solid = new Map<MeshData, T.BufferGeometry>()
  #line = new Map<MeshData, T.BufferGeometry>()
  onPick: (row: number | null, id: string | null) => void = () => {}
  /** An organizer was double-clicked. */
  onOpen: (id: string) => void = () => {}
  #tapped = { id: null as string | null, at: 0 }
  /** Asked while an organizer is dragged. The pose is where its own shape goes, and the rest shows what else changes. */
  onDrag: (id: string, dx: number, dy: number) => { pose: Pose | null; ok: boolean; ghosts: Ghost[] } | null = () => null
  onDrop: (id: string, dx: number, dy: number) => void = () => {}
  /** Drawing on open floor. `to` is null for a click. Returns what to show. */
  onDraw: (from: P2, to: P2 | null, done: boolean) => Ghost[] = () => []
  /** The framed thing's top moved this far. */
  onLift: (dz: number, done: boolean) => Ghost[] = () => []
  /** Some sides of the framed thing moved this far. */
  onStretch: (sides: Sides, dx: number, dy: number, done: boolean) => Ghost[] = () => []
  #drawing = false
  #ghosts = new T.Group()
  #frame: Frame | null = null
  #grips: { el: HTMLElement; at: P2 | null }[] = []
  #mark: { rect: Rect; z: number; h: number } | null = null
  #on: boolean[] = []
  #carrying = false
  #note = document.createElement('span')

  constructor(host: HTMLElement, tags: HTMLElement[]) {
    this.#tags = tags
    this.#gl = new T.WebGLRenderer({ antialias: true, alpha: true })
    this.#gl.setPixelRatio(Math.min(devicePixelRatio, 2))
    this.#gl.toneMapping = T.NeutralToneMapping
    this.#gl.localClippingEnabled = true
    const el = this.#gl.domElement
    host.append(el)
    this.#scene.environment = new T.PMREMGenerator(this.#gl).fromScene(new RoomEnvironment(), 0.04).texture
    this.#scene.environmentIntensity = 0.7
    const sun = new T.DirectionalLight(0xffffff, 1.5); sun.position.set(-0.6, -1, 1.6)
    this.#scene.add(sun, this.#group, this.#ghosts)
    this.#note.className = 'size'; host.append(this.#note)
    this.#cam.up.set(0, 0, 1)

    // Added before the orbit controls, so a drag on an organizer wins.
    let from: { x: number; y: number; id: string | null; at: T.Vector3; moved: boolean; pen: P2 | null } | null = null
    const floor = (e: PointerEvent, z: number) => this.#ray(e).ray.intersectPlane(new T.Plane(new T.Vector3(0, 0, 1), -z), new T.Vector3())
    el.addEventListener('pointerdown', e => {
      if (!e.isPrimary || e.button !== 0) return
      const hit = this.#hit(e), id: string | null = hit?.object.userData.id ?? null
      from = { x: e.clientX, y: e.clientY, id, at: hit?.point ?? new T.Vector3(), moved: false, pen: !id && this.#drawing ? this.#inside(floor(e, 0)) : null }
      this.#orbit.enabled = !id && !from.pen
      if (!this.#orbit.enabled) el.setPointerCapture(e.pointerId)
    }, { capture: true })
    el.addEventListener('pointermove', e => {
      if (!from) return
      from.moved ||= Math.hypot(e.clientX - from.x, e.clientY - from.y) > 4
      if (from.pen && from.moved) { const to = this.#inside(floor(e, 0)); if (to) this.#ghost(this.onDraw(from.pen, to, false)); return }
      const p = from.id && from.moved && floor(e, from.at.z), r = p && this.onDrag(from.id!, p.x - from.at.x, p.y - from.at.y)
      if (!r) return
      this.#carrying = true; this.#ghost(r.ghosts)
      for (const g of this.#group.children) if (r.pose && g.userData.id === from.id) { stand(g, r.pose); g.traverse(o => { o.userData.held = r.ok ? 'ok' : 'bad' }) }
      this.#style()
    })
    const end = (e: PointerEvent, keep: boolean) => {
      const f = from; from = null; this.#orbit.enabled = true
      if (!f) return
      if (this.#carrying) { this.#carrying = false; this.#ghost([]) }
      this.#group.traverse(o => { delete o.userData.held })
      if (f.pen) { this.#tapped.id = null; this.#ghost([]); if (keep) this.onDraw(f.pen, f.moved ? this.#inside(floor(e, 0)) : null, true) }
      else if (!f.moved) { if (keep) { this.onPick(this.#hit(e)?.object.userData.row ?? null, f.id); this.#tap(f.id) } }
      else if (f.id) { const p = floor(e, f.at.z); if (p && keep) this.onDrop(f.id, p.x - f.at.x, p.y - f.at.y); else this.onDrop(f.id, 0, 0) }
      this.#style()
    }
    el.addEventListener('pointerup', e => end(e, true))
    el.addEventListener('pointercancel', e => end(e, false))

    // Eight grips around the framed bin. They sit on top of the picture, so
    // they stay the same size and are never hidden behind a tool.
    for (const at of [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]] as P2[]) {
      const sides: Sides = [at[0] < 0, at[1] < 0, at[0] > 0, at[1] > 0]
      const g = this.#grip(host, 'grip', !at[0] ? 'ns-resize' : !at[1] ? 'ew-resize' : at[0] === at[1] ? 'nesw-resize' : 'nwse-resize',
        (e, f) => floor(e, f.z), (a, b, done) => this.onStretch(sides, b.x - a.x, b.y - a.y, done))
      this.#grips.push({ el: g, at })
    }
    // One more sets the height, by sliding along an upright line.
    const g = this.#grip(host, 'grip lift', 'ns-resize', (e, f) => {
      const { origin: o, direction: u } = this.#ray(e).ray, foot = new T.Vector3(...liftAt(f, !!this.#mark)).add(this.#group.position), q = foot.clone().sub(o)
      const flat = 1 - u.z * u.z
      return flat < 1e-3 ? null : foot.setZ(foot.z + (u.z * u.dot(q) - q.z) / flat)
    }, (a, b, done) => this.onLift(b.z - a.z, done))
    this.#grips.push({ el: g, at: null })

    this.#orbit = new OrbitControls(this.#cam, el)
    this.#orbit.addEventListener('change', () => this.#draw())
    this.#orbit.addEventListener('start', () => this.#framed = null)
    new ResizeObserver(() => {
      const { clientWidth: w, clientHeight: h } = host
      if (!w || !h) return
      this.#gl.setSize(w, h); this.#cam.aspect = w / h; this.#cam.updateProjectionMatrix()
      if (this.#framed) this.look(this.#framed); else this.#draw()
    }).observe(host)
  }

  /** A handle on the frame. `where` turns a pointer into a point, and `move` says what that does. */
  #grip(host: HTMLElement, name: string, cursor: string, where: (e: PointerEvent, f: Frame) => T.Vector3 | null, move: (from: T.Vector3, to: T.Vector3, done: boolean) => Ghost[]) {
    const g = document.createElement('i'); g.className = name; g.style.cursor = cursor
    let start: { p: T.Vector3; frame: Frame; at: P2 } | null = null
    g.addEventListener('pointerdown', e => {
      const p = this.#frame && e.button === 0 ? where(e, this.#frame) : null
      if (!p) return
      e.preventDefault(); e.stopPropagation(); g.setPointerCapture(e.pointerId); start = { p, frame: this.#frame!, at: [e.clientX, e.clientY] }
    })
    g.addEventListener('pointermove', e => {
      const p = start && where(e, start.frame)
      if (!start || !p) return
      const l = move(start.p, p, false); this.#ghost(l)
      if (l[0]) this.#frame = { ...start.frame, rect: l[0].rect, z: l[0].z + l[0].h }
    })
    const stop = (e: PointerEvent, keep: boolean) => {
      const s = start, p = s && where(e, s.frame); start = null
      if (!s) return
      this.#frame = s.frame; this.#ghost([])
      const far = Math.hypot(e.clientX - s.at[0], e.clientY - s.at[1]) > 2
      if (p && keep && far) move(s.p, p, true)
      // The first click brings the grips up, so the second one can land on a grip.
      else if (keep && !far) this.#tap(this.#id)
    }
    g.addEventListener('pointerup', e => stop(e, true)); g.addEventListener('pointercancel', e => stop(e, false))
    host.append(g)
    return g
  }

  #tap(id: string | null) {
    const now = performance.now(), twice = id !== null && id === this.#tapped.id && now - this.#tapped.at < 450
    this.#tapped = { id: twice ? null : id, at: now }
    if (twice) this.onOpen(id)
  }

  /** A point on the floor in the drawer's own measurements. */
  #inside(p: T.Vector3 | null): P2 | null { return p && [p.x - this.#group.position.x, p.y - this.#group.position.y] }

  /** Shows boxes in place of the bins they stand for. */
  #ghost(list: Ghost[]) {
    this.#ghosts.traverse(o => { if (o instanceof T.Mesh || o instanceof T.LineSegments) { o.geometry.dispose(); (o.material as T.Material).dispose() } })
    this.#ghosts.clear(); this.#ghosts.position.copy(this.#group.position)
    const ids = new Set(list.filter(g => !g.real && !g.open).map(g => g.id))
    for (const g of this.#group.children) if (g.userData.id) g.visible = !ids.has(g.userData.id)
    list.forEach((g, k) => {
      if (g.real) return
      const [w, d] = [g.rect[2] - g.rect[0], g.rect[3] - g.rect[1]], tone = g.ok ? (this.#dark ? 0x7fa9c4 : 0x5f93b3) : (this.#dark ? 0xd9776f : 0xd0675f)
      const box = new T.Mesh(new T.BoxGeometry(Math.max(w, 0.5), Math.max(d, 0.5), g.h), new T.MeshStandardMaterial({ color: tone, transparent: true, opacity: g.open ? 0.12 : k ? 0.3 : 0.5, depthWrite: !g.open, roughness: 1 }))
      box.position.set((g.rect[0] + g.rect[2]) / 2, (g.rect[1] + g.rect[3]) / 2, g.z + g.h / 2)
      const rim = new T.LineSegments(new T.EdgesGeometry(box.geometry), new T.LineBasicMaterial({ color: tone })); rim.position.copy(box.position)
      this.#ghosts.add(box, rim)
    })
    this.#note.textContent = list[0]?.text ?? ''
    this.#note.dataset.at = list[0] ? JSON.stringify([(list[0].rect[0] + list[0].rect[2]) / 2, (list[0].rect[1] + list[0].rect[3]) / 2, list[0].z + list[0].h]) : ''
    this.#draw()
  }

  /** Dragging on open floor draws a bin instead of turning the view. */
  pen(on: boolean) { this.#drawing = on; this.#gl.domElement.style.cursor = on ? 'crosshair' : '' }
  /** Puts grips around something, or takes them away. `z` is its top. */
  grips(rect: Rect | null, z = 0, lift = false) { this.#frame = rect && { rect, z, lift }; this.#draw() }
  /** Where the second set of sizes goes. */
  mark(rect: Rect | null, z = 0, h = 0) { this.#mark = rect && { rect, z, h }; this.#draw() }

  #ray(e: PointerEvent) {
    const r = this.#gl.domElement.getBoundingClientRect(), ray = new T.Raycaster()
    ray.setFromCamera(new T.Vector2((e.clientX - r.left) / r.width * 2 - 1, 1 - (e.clientY - r.top) / r.height * 2), this.#cam)
    return ray
  }
  #hit(e: PointerEvent) {
    const all: T.Object3D[] = []
    this.#group.traverse(o => { if (o instanceof T.Mesh && o.visible && o.userData.role !== 'drawer') all.push(o) })
    return this.#ray(e).intersectObjects(all, false)[0]
  }

  #geometry(m: MeshData) {
    let g = this.#solid.get(m)
    if (!g) {
      g = new T.BufferGeometry()
      g.setAttribute('position', new T.BufferAttribute(m.positions, 3)); g.setAttribute('normal', new T.BufferAttribute(m.normals, 3)); g.setIndex(new T.BufferAttribute(m.indices, 1))
      this.#solid.set(m, g)
    }
    return g
  }
  #edges(s: Shown, guess: boolean) {
    let g = this.#line.get(s.mesh)
    if (!g && s.edges?.length) { g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(s.edges, 3)) }
    // The quick preview has no edge list, so find the sharp ones.
    else if (!g && guess) g = new T.EdgesGeometry(this.#geometry(s.mesh), 32)
    if (g) this.#line.set(s.mesh, g)
    return g
  }

  #make(shown: Shown[], id: string | undefined, guess: boolean, paint?: Paint): T.Group {
    const out = new T.Group()
    // What is joined to a lid is lifted off with it.
    let up = 0
    // Outlines around every groove would hide the color that fills them.
    const busy = new Set<Shown>()
    shown.forEach((s, k) => { if (s.zone === 'pattern') busy.add(s).add(shown.slice(0, k).findLast(o => o.role !== 'label' && o.role !== 'rim')!) })
    for (const s of shown) for (const c of [[0, 0, 0], ...(s.copies ?? [])]) {
      if (s.role !== 'label' && s.role !== 'rim') up = s.role === 'lid' && !guess ? 22 : 0
      const m = new T.Mesh(this.#geometry(s.mesh), new T.MeshStandardMaterial())
      m.userData = { role: s.role, row: s.row, id, color: s.role === 'tool' ? undefined : paint ? paint(s) : s.color }
      m.position.set(c[0], c[1], c[2] + up)
      out.add(m)
      const e = s.role !== 'tool' && s.role !== 'label' && !busy.has(s) && this.#edges(s, guess)
      if (s.motion) m.userData.travel = { ...s.motion, from: m.position.clone() }
      if (e) { const l = new T.LineSegments(e, new T.LineBasicMaterial({ transparent: true })); l.position.copy(m.position); l.userData = { role: 'edge', travel: m.userData.travel }; out.add(l) }
    }
    return out
  }

  #swap(next: T.Object3D[], used: Set<MeshData>, size: P3) {
    this.#group.traverse(o => { if (o instanceof T.Mesh || o instanceof T.LineSegments) { (o.material as T.Material).dispose(); if (o.userData.role === 'drawer' || o.userData.role === 'wait') o.geometry.dispose() } })
    this.#group.clear(); if (next.length) this.#group.add(...next)
    for (const map of [this.#solid, this.#line]) for (const [m, g] of map) if (!used.has(m)) { g.dispose(); map.delete(m) }
    // Keep a named view filled when the design grows or shrinks a lot.
    const was = Math.hypot(...this.#size), now = Math.hypot(...size)
    this.#size = size
    if (this.#framed && Math.abs(now / was - 1) > 0.15) this.look(this.#framed)
    this.#style()
  }

  /** One design on its own. */
  /** `beside` puts copies around it, to show how they fit together. */
  show(shown: Shown[], size: P3, guess = false, beside: { at: P3; turn: boolean }[] = [], paint?: Paint) {
    this.#frame = this.#mark = null; this.#ghost([])
    this.#group.position.set(0, 0, 0)
    const alone = this.#make(shown, undefined, guess, paint); alone.userData.id = ALONE
    const others = beside.map(n => { const g = this.#make(shown, undefined, guess); g.position.set(...n.at); if (n.turn) g.rotation.z = Math.PI; g.traverse(o => { o.userData.beside = true; delete o.userData.travel }); return g })
    this.#swap([alone, ...others], new Set(shown.map(s => s.mesh)), size)
  }

  /** Moves the parts of a box to where they are when it is this far open, from 0 to 1. */
  open(by: number) {
    this.#group.traverse(o => {
      const m = o.userData.travel as (Motion & { from: T.Vector3 }) | undefined
      if (!m) return
      const k = Math.min(1, Math.max(0, (by - m.span[0]) / (m.span[1] - m.span[0]))), at = new T.Vector3(...m.at)
      if (m.axis === 'y') { o.position.copy(m.from); o.position.y += m.rise * k; return }
      o.quaternion.setFromAxisAngle(m.axis === 'x' ? new T.Vector3(1, 0, 0) : new T.Vector3(0, 0, 1), m.turn * k * Math.PI / 180)
      o.position.copy(m.from).sub(at).applyQuaternion(o.quaternion).add(at); o.position.z += m.rise * k
    })
    this.#draw()
  }

  /** A drawer and everything standing in it. */
  drawer(size: P3, all: Stood[]) {
    const [w, d, h] = size, next: T.Object3D[] = all.map(s => { const g = this.#make(s.shown, s.id, true, s.paint); g.userData.id = s.id
      // A plain box holds the place until the real shape is ready.
      if (!s.shown.length && s.h) { const m = new T.Mesh(new T.BoxGeometry(s.pose.w, s.pose.d, s.h), new T.MeshStandardMaterial()); m.position.z = s.h / 2; m.userData = { role: 'wait', id: s.id }; g.add(m) }
      stand(g, s.pose); return g })
    // Only the far sides of the box are drawn, so the near ones never hide it.
    const box = new T.Mesh(new T.BoxGeometry(w, d, h), new T.MeshStandardMaterial({ side: T.BackSide })); box.position.set(w / 2, d / 2, h / 2 - 0.3); box.userData = { role: 'drawer' }
    const rim = new T.LineSegments(new T.EdgesGeometry(box.geometry), new T.LineBasicMaterial()); rim.position.copy(box.position); rim.userData = { role: 'drawer' }
    this.#group.position.set(-w / 2, -d / 2, 0)
    this.#ghost([])
    this.#swap([box, rim, ...next], new Set(all.flatMap(s => s.shown.map(x => x.mesh))), size)
  }

  set(o: Partial<ViewOptions>) { Object.assign(this.#opt, o); this.#style() }
  theme(dark: boolean) { this.#dark = dark; this.#style() }
  select(row: number | null, id: string | null = null, bad: Set<string> = new Set()) { this.#row = row; this.#id = id; this.#bad = bad; this.#style() }
  /** Which sizes to show: three for the whole thing, then three for the marked one. */
  label(on: boolean[]) { this.#on = on; this.#draw() }

  #style() {
    const d = this.#dark, clip = this.#opt.section ? [this.#clip] : []
    this.#group.traverse(o => {
      const { role, id, held } = o.userData
      if (o instanceof T.LineSegments) {
        const m = o.material as T.LineBasicMaterial
        o.visible = role === 'drawer' || this.#opt.edges && !o.userData.beside
        m.clippingPlanes = role === 'drawer' ? [] : clip
        if (role === 'drawer') m.color.set(d ? 0x5a616b : 0x8b95a0); else { m.color.set(d ? 0x0d0e10 : 0x5c6670); m.opacity = d ? 0.7 : 0.55 }
      } else if (o instanceof T.Mesh) {
        const m = o.material as T.MeshStandardMaterial, tool = role === 'tool'
        if (role === 'drawer') { m.color.set(d ? 0x2a2c31 : 0xc9cfd6); m.roughness = 1; return }
        const on = tool && !id && o.userData.row === this.#row && this.#row !== null
        const wrong = held ? held === 'bad' : id && this.#bad.has(id), own: string | undefined = o.userData.color, mine = !!id && id === this.#id
        o.visible = !tool || this.#opt.tools
        m.color.set(on ? (d ? 0x9cc3dd : 0x3b7ba0) : tool ? (d ? 0x9ba0a6 : 0x9aa1a8) : wrong ? (d ? 0xd9776f : 0xe08a83) : own ? own : mine ? (d ? 0x7fa9c4 : 0x8fb9d1)
          : role === 'foam' ? 0x2a2c30 : role === 'lid' || role === 'divider' || role === 'part' ? (d ? 0x8f98a3 : 0xc3ccd4) : role === 'plate' ? (d ? 0x7c828b : 0xb4bcc5) : d ? 0xb4b9c0 : 0xe4e7ea)
        // The lights would wash a picked color out, next to its swatch.
        if (own && !on && !wrong) m.color.multiplyScalar(0.68)
        // Its colors still show while it is selected.
        m.emissive.set(own && mine && !wrong ? (d ? 0x1d4560 : 0x17405c) : 0)
        if (o.userData.beside) m.color.set(d ? 0x565b63 : 0xc2c9d0)
        m.metalness = tool ? 0.85 : 0; m.roughness = tool ? 0.34 : role === 'foam' ? 0.95 : 0.72
        const side = this.#opt.section ? T.DoubleSide : T.FrontSide
        if (m.side !== side) m.needsUpdate = true
        m.side = side; m.clippingPlanes = clip
        m.polygonOffset = true; m.polygonOffsetFactor = 1; m.polygonOffsetUnits = 1
      }
    })
    this.#draw()
  }

  /** Points the camera and frames everything. */
  look(from: Look | 'keep') {
    const box = new T.Box3()
    this.#group.updateMatrixWorld(true)
    this.#group.traverse(o => { if (o.visible && (o instanceof T.Mesh)) box.expandByObject(o) })
    if (box.isEmpty()) return
    const c = box.getCenter(new T.Vector3()), s = box.getSize(new T.Vector3()), top = from === 'top' || (from === 'keep' && !this.#orbit.enableRotate)
    const dir = top ? [0, -0.001, 1] : { iso: [-0.62, -1.15, 0.95], front: [0, -1, 0.02], bottom: [-0.45, -0.85, -1.15], keep: this.#cam.position.clone().sub(this.#orbit.target).toArray() }[from as 'iso']
    if (from !== 'keep') this.#framed = from
    // From above, a long lens keeps walls from leaning, and dragging pans.
    this.#cam.fov = top ? 6 : 32
    this.#orbit.enableRotate = !top
    this.#orbit.mouseButtons.LEFT = top ? T.MOUSE.PAN : T.MOUSE.ROTATE
    this.#orbit.touches.ONE = top ? T.TOUCH.PAN : T.TOUCH.ROTATE
    const half = Math.tan(T.MathUtils.degToRad(this.#cam.fov / 2)), a = this.#cam.aspect
    const dist = top ? Math.max(s.y / 2, s.x / 2 / a) / half * 1.16 + s.z : s.length() / 2 / Math.sin(Math.atan(half)) / Math.min(1, a) * 1.06
    this.#cam.near = dist / 60; this.#cam.far = dist * 12; this.#cam.updateProjectionMatrix()
    this.#orbit.target.copy(c)
    this.#cam.position.copy(new T.Vector3(...dir as P3).normalize().multiplyScalar(dist).add(c))
    this.#orbit.update(); this.#draw()
  }

  #draw() {
    if (this.#due) return
    this.#due = true
    requestAnimationFrame(() => { this.#due = false; this.#gl.render(this.#scene, this.#cam); this.#place() })
  }

  #place() {
    const c = this.#gl.domElement, upright = this.#orbit.enableRotate, busy = this.#ghosts.children.length > 0 || this.#carrying, m = this.#mark
    const spot = (el: HTMLElement, x: number, y: number, z: number, dx = 0, dy = 0) => {
      const p = new T.Vector3(x, y, z).add(this.#group.position).project(this.#cam)
      el.style.transform = `translate(${(p.x + 1) / 2 * c.clientWidth + dx}px, ${(1 - p.y) / 2 * c.clientHeight + dy}px) translate(-50%, -50%)`
      return p.z < 1
    }
    const f = this.#carrying ? null : this.#frame
    for (const g of this.#grips) {
      g.el.style.display = f && (g.at || (f.lift && upright)) ? '' : 'none'
      if (f && g.at) spot(g.el, f.rect[g.at[0] < 0 ? 0 : 2] * (g.at[0] ? 1 : 0.5) + (g.at[0] ? 0 : f.rect[0] / 2), f.rect[g.at[1] < 0 ? 1 : 3] * (g.at[1] ? 1 : 0.5) + (g.at[1] ? 0 : f.rect[1] / 2), f.z)
      else if (f) {
        spot(g.el, ...liftAt(f, !!m))
        // On a very small bin it would leave nowhere to grab the bin itself.
        const [a, b] = [f.rect.slice(0, 2), f.rect.slice(2)].map(([x, y]) => new T.Vector3(x, y, f.z).add(this.#group.position).project(this.#cam))
        if (m && Math.hypot((a.x - b.x) * c.clientWidth, (a.y - b.y) * c.clientHeight) / 2 < 48) g.el.style.display = 'none'
      }
    }
    this.#note.style.display = this.#note.textContent ? '' : 'none'
    if (this.#note.dataset.at) spot(this.#note, ...JSON.parse(this.#note.dataset.at) as P3)
    const [w, d, h] = this.#size, g = 7 + Math.max(w, d) * 0.02, [ox, oy] = [this.#group.position.x, this.#group.position.y]
    const back = !!m && m.rect[1] < d * 0.2, left = !!m && m.rect[0] + m.rect[2] > w
    const at: (() => boolean)[] = [
      () => spot(this.#tags[0], -ox, -d / 2 - g - oy, 0, 0, 8), () => spot(this.#tags[1], w / 2 + g - ox, -oy, 0, 10), () => spot(this.#tags[2], -w / 2 - g * 0.6 - ox, -d / 2 - g * 0.6 - oy, h / 2, -8),
      // These stand beside the edges they measure, on the sides that face the middle of the drawer.
      () => !!m && spot(this.#tags[3], (m.rect[0] + m.rect[2]) / 2, m.rect[back ? 3 : 1], m.z + m.h, 0, back ? -22 : 22),
      () => !!m && spot(this.#tags[4], m.rect[left ? 0 : 2], (m.rect[1] + m.rect[3]) / 2, m.z + m.h, left ? -36 : 36),
      () => !!m && spot(this.#tags[5], m.rect[left ? 2 : 0], m.rect[1], m.z + m.h / 2, left ? 26 : -26),
    ]
    this.#tags.forEach((t, i) => { t.style.display = this.#opt.sizes && this.#on[i] && !(i > 2 && busy) && !(i % 3 === 2 && !upright) && at[i]() ? '' : 'none' })
  }
}

/** The height grip stands on the front edge, or in the middle of a selected bin, clear of its sizes. */
const liftAt = (f: Frame, mid: boolean): P3 => mid ? [(f.rect[0] + f.rect[2]) / 2, (f.rect[1] + f.rect[3]) / 2, f.z] : [f.rect[0] + (f.rect[2] - f.rect[0]) / 4, f.rect[1], f.z]

function stand(g: T.Object3D, p: Pose) {
  const [w, d] = p.turn % 2 ? [p.d, p.w] : [p.w, p.d]
  g.position.set(p.x + w / 2, p.y + d / 2, p.z); g.rotation.set(0, 0, p.turn * Math.PI / 2)
}
