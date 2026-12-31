// Exact engine: turns the same recipe into true CAD solids for STEP.
import type { OcctKernel, ShapeHandle } from 'occt-wasm'
import type { Loop, MeshData, Node, P2, Part, Section } from './types.ts'

type V3 = { x: number; y: number; z: number }
const v = (x: number, y: number, z: number): V3 => ({ x, y, z })
/** Curves end this far above a surface, so the two cross and never just touch. */
const LIFT = 0.03
const same = (a: number, b: number) => Math.abs(a - b) < 1e-9

export interface Facts { valid: boolean; solids: number; volume: number; kinds: Record<string, number> }
export interface Group { name: string; parts: Part[]; at: number[][] }
export interface Assembled { step: string; back: Facts; parts: Facts[]; solids: number; volume: number }

/** Names some CAD programs can't read are written in plain letters. */
const plain = (s: string) => s.replace(/×/g, 'x').normalize('NFKD').replace(/[^\x20-\x7e]/g, '')

export class SolidEngine {
  #k: OcctKernel
  #made = new Map<string, ShapeHandle>()
  constructor(k: OcctKernel) { this.#k = k }

  /** Frees every shape. */
  clear() { this.#k.releaseAll(); this.#made.clear() }

  /** One finished shape: joined faces merged, wrapper removed. */
  build(n: Node): ShapeHandle {
    const list = this.#list(n)
    let s = list.length > 1 ? this.#k.fuseAll(list) : list[0]
    s = this.#k.unifySameDomain(s)
    const solids = this.#k.getSubShapes(s, 'solid')
    return solids.length === 1 ? solids[0] : s
  }

  #one(n: Node): ShapeHandle {
    const l = this.#list(n)
    return l.length > 1 ? this.#k.fuseAll(l) : l[0]
  }

  /** Shapes that together make up the node. Keeping them apart saves unions. */
  #list(n: Node): ShapeHandle[] {
    const k = this.#k
    switch (n.op) {
      case 'stack': return [this.#move(this.#once('s' + JSON.stringify(n.secs), () => this.#stack(n.secs)), n.x, n.y, 0)]
      case 'loft': {
        const parts: ShapeHandle[] = [], w = (i: number) => this.#wire(n.secs[i][1], 'z', n.secs[i][0])
        for (let i = 0; i + 1 < n.secs.length; i++) {
          const [a, b] = [n.secs[i], n.secs[i + 1]]
          parts.push(JSON.stringify(a[1]) === JSON.stringify(b[1]) ? k.extrude(k.makeFace(w(i)), 0, 0, b[0] - a[0]) : k.loft([w(i), w(i + 1)], true, true))
        }
        return [parts.length > 1 ? k.fuseAll(parts) : parts[0]]
      }
      case 'pocket': {
        const { w, d, h, r, rb } = n
        return [this.#move(this.#once(`p${w},${d},${h},${r},${rb}`, () => this.#pocket(w, d, h, r, rb)), n.x, n.y, n.z)]
      }
      case 'cone': return [this.#move(this.#once(`c${n.r1},${n.r2},${n.h}`, () => same(n.r1, n.r2) ? k.makeCylinder(n.r1, n.h) : k.makeCone(n.r1, n.r2, n.h)), n.x, n.y, n.z)]
      case 'prism': {
        const [first, ...holes] = n.loops.map(l => this.#wire(l, n.axis, n.at))
        let face = k.makeFace(first)
        if (holes.length) face = k.cutAll(face, holes.map(w => k.makeFace(w)))
        const h = n.h
        const s = n.axis === 'x' ? k.extrude(face, h, 0, 0) : n.axis === 'y' ? k.extrude(face, 0, h, 0) : k.extrude(face, 0, 0, h)
        return k.getSubShapes(s, 'solid')
      }
      case 'turn': {
        const s = k.revolve(k.makeFace(this.#wire(n.outline, 'y', 0)), { point: v(0, 0, 0), direction: v(0, 0, 1) }, 2 * Math.PI)
        return [this.#move(s, n.x, n.y, 0)]
      }
      case 'flare': return [this.#move(this.#once(`f${n.w},${n.d},${n.r},${n.e}`, () => this.#flare(n.w, n.d, n.r, n.e)), n.x, n.y, n.z)]
      case 'thread': return [k.threadGroove(v(n.x, n.y, n.z), v(0, 0, 1), { pitch: n.pitch, length: n.h, coverRadius: n.r, rootRadius: n.root, coverHalfWidth: n.wide, rootHalfWidth: n.narrow, phase: n.at - n.z })]
      case 'fuse': return n.items.flatMap(i => this.#list(i))
      case 'cut': return [k.cutAll(this.#one(n.base), n.tools.flatMap(t => this.#list(t)))]
      // A rim and the body under it are two halves of one shape.
      case 'common': return [k.common(this.#once('n' + JSON.stringify(n.a), () => this.#one(n.a)), this.#one(n.b))]
      case 'at': { const l = this.#list(n.item); return n.at.flatMap(p => l.map(s => this.#move(s, ...p))) }
      case 'place': return this.#list(n.item).map(s => k.transform(s, n.m))
    }
  }

  #once(key: string, make: () => ShapeHandle): ShapeHandle {
    let s = this.#made.get(key)
    if (s === undefined) this.#made.set(key, s = make())
    return s
  }
  #move(s: ShapeHandle, x: number, y: number, z: number) { return x || y || z ? this.#k.translate(s, x, y, z) : s }

  #rect(s: Section): ShapeHandle {
    const { r, z } = s, x = s.w / 2, y = s.d / 2, c = r * (1 - Math.SQRT1_2), e: ShapeHandle[] = [], k = this.#k
    const line = (a: P2, b: P2) => { if (Math.hypot(a[0] - b[0], a[1] - b[1]) > 1e-7) e.push(k.makeLineEdge(v(...a, z), v(...b, z))) }
    const arc = (a: P2, m: P2, b: P2) => e.push(k.makeArcEdge(v(...a, z), v(...m, z), v(...b, z)))
    line([-x + r, -y], [x - r, -y]); arc([x - r, -y], [x - c, -y + c], [x, -y + r])
    line([x, -y + r], [x, y - r]); arc([x, y - r], [x - c, y - c], [x - r, y])
    line([x - r, y], [-x + r, y]); arc([-x + r, y], [-x + c, y - c], [-x, y - r])
    line([-x, y - r], [-x, -y + r]); arc([-x, -y + r], [-x + c, -y + c], [-x + r, -y])
    return k.makeWire(e)
  }

  #stack(secs: Section[]): ShapeHandle {
    const k = this.#k, parts: ShapeHandle[] = []
    for (let i = 0; i + 1 < secs.length; i++) {
      const a = secs[i], b = secs[i + 1]
      parts.push(same(a.w, b.w) && same(a.d, b.d) && same(a.r, b.r) ? k.extrude(k.makeFace(this.#rect(a)), 0, 0, b.z - a.z) : k.loft([this.#rect(a), this.#rect(b)], true, true))
    }
    return parts.length > 1 ? k.fuseAll(parts) : parts[0]
  }

  #pocket(w: number, d: number, h: number, r: number, rb: number): ShapeHandle {
    const k = this.#k, box = this.#stack([{ w, d, r, z: 0 }, { w, d, r, z: h }])
    if (rb <= 0.01) return box
    const low = k.getSubShapes(box, 'edge').filter(e => k.getBoundingBox(e).zmax < 0.01)
    return k.fillet(box, low, rb)
  }

  /** An opening whose edge curves outward by e, ending just above zero. */
  #flare(w: number, d: number, r: number, e: number): ShapeHandle {
    const k = this.#k, o = e + 0.4, at = (g: number, z: number): Section => ({ w: w + 2 * g, d: d + 2 * g, r: r + g, z })
    const s = k.getSubShapes(k.fuseAll([this.#stack([at(0, -e), at(0, LIFT)]), this.#stack([at(o, LIFT), at(o, 1)])]), 'solid')[0]
    const near = (a: number, b: number) => Math.abs(a - b) < 1e-3
    const seam = k.getSubShapes(s, 'edge').filter(x => { const b = k.getBoundingBox(x); return near(b.zmin, LIFT) && near(b.zmax, LIFT) && b.xmin > -w / 2 - 0.1 && b.xmax < w / 2 + 0.1 && b.ymin > -d / 2 - 0.1 && b.ymax < d / 2 + 0.1 })
    return k.fillet(s, seam, e)
  }

  #wire(l: Loop, axis: 'x' | 'y' | 'z', at: number): ShapeHandle {
    const k = this.#k, e: ShapeHandle[] = []
    const p = (q: P2) => axis === 'x' ? v(at, q[0], q[1]) : axis === 'y' ? v(q[0], at, q[1]) : v(q[0], q[1], at)
    let a = l.start
    for (const s of l.segs) {
      if ('line' in s) { e.push(k.makeLineEdge(p(a), p(s.line))); a = s.line }
      else { e.push(k.makeArcEdge(p(a), p(s.arc[0]), p(s.arc[1]))); a = s.arc[1] }
    }
    if (Math.hypot(a[0] - l.start[0], a[1] - l.start[1]) > 1e-7) e.push(k.makeLineEdge(p(a), p(l.start)))
    return k.makeWire(e)
  }

  mesh(s: ShapeHandle, tol = 0.05): MeshData {
    const m = this.#k.tessellate(s, { linearDeflection: tol, angularDeflection: 0.35 })
    return { positions: m.positions, normals: m.normals, indices: m.indices }
  }

  /** Edge lines as point pairs. */
  edges(s: ShapeHandle): Float32Array {
    const w = this.#k.wireframe(s, { source: 'triangulation' }), out: number[] = []
    for (let g = 0; g < w.edgeGroups.length; g += 3) {
      // Both numbers count coordinates, not points.
      const at = w.edgeGroups[g], n = w.edgeGroups[g + 1]
      for (let i = 0; i + 6 <= n; i += 3) for (let c = 0; c < 6; c++) out.push(w.points[at + i + c])
    }
    return new Float32Array(out)
  }

  facts(s: ShapeHandle) {
    const k = this.#k, kinds: Record<string, number> = {}
    for (const f of k.getSubShapes(s, 'face')) { const t = k.surfaceType(f); kinds[t] = (kinds[t] ?? 0) + 1 }
    return { valid: k.isValid(s), solids: k.subShapeCount(s, 'solid'), volume: k.getVolume(s), kinds }
  }

  /** One STEP file with every design in each of its places. Each design's
   * shape is written once, by name, and then only placed. */
  assemble(groups: Group[]): Assembled {
    const doc = this.#k.createXCAFDocument(), parts: Facts[] = []
    let solids = 0, volume = 0
    try {
      const root = doc.addShape(this.#k.makeCompound([]), { name: 'Drawer', assembly: true })
      for (const g of groups) for (const p of g.parts) {
        const only = g.parts.filter(o => o.role === 'print').length === 1
        const s = this.build(p.node), f = this.facts(s), name = plain(p.role === 'print' && only ? g.name : `${g.name} ${p.name}`), part = doc.addShape(s, { name })
        // Loose copies, such as dividers, sit beside the first one.
        const at = g.at.flatMap(m => [[0, 0, 0], ...p.copies].map(([x, y, z]) => [0, 4, 8].flatMap(r => [m[r], m[r + 1], m[r + 2], m[r] * x + m[r + 1] * y + m[r + 2] * z + m[r + 3]])))
        at.forEach((matrix, i) => doc.addReference(root, part, { matrix, name: at.length > 1 ? `${name} ${i + 1}` : name }))
        parts.push(f); solids += f.solids * at.length; volume += f.volume * at.length
      }
      const step = doc.exportSTEP()
      return { step, back: this.facts(this.#k.importStep(step)), parts, solids, volume }
    } finally { doc.close() }
  }

  /** Writes STEP, reads it back, and reports what is really in the file. */
  step(shapes: ShapeHandle[]): { text: string; back: ReturnType<SolidEngine['facts']> } {
    const text = this.#k.exportStep(shapes.length > 1 ? this.#k.makeCompound(shapes) : shapes[0])
    return { text, back: this.facts(this.#k.importStep(text)) }
  }
}
