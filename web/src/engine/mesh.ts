// Fast engine: turns a recipe into a closed triangle mesh for the live view.
import type { ManifoldToplevel, Manifold, CrossSection } from 'manifold-3d'
import type { Loop, MeshData, Node, P2, Section } from './types.ts'

const TOL = 0.02 // largest gap in mm between a curve and its flat pieces

const steps = (r: number, sweep: number) => Math.max(2, Math.ceil(sweep / (2 * Math.acos(1 - Math.min(TOL / Math.max(r, TOL * 1.01), 0.5)))))
const circle = (r: number) => Math.max(16, 4 * steps(r, Math.PI / 2))

export class MeshEngine {
  #w: ManifoldToplevel
  #live: { delete(): void }[] = []
  #made = new Map<string, Manifold>()
  constructor(w: ManifoldToplevel) { this.#w = w }

  #k<T extends { delete(): void }>(x: T): T { this.#live.push(x); return x }
  /** Frees everything made since the last call. */
  clear() { for (const x of this.#live) x.delete(); this.#live = []; this.#made.clear() }

  solid(n: Node): Manifold {
    const M = this.#w.Manifold
    switch (n.op) {
      case 'stack': return this.#rings(n.x, n.y, n.secs)
      case 'loft': {
        // Every outline gets the same points, enough for its widest curve.
        const need = n.secs.map(s => sweeps(s[1])), k = need[0].map((_, i) => Math.max(...need.map(q => q[i])))
        const rings = n.secs.map(([z, l]) => flatten(l, k).map(([x, y]): [number, number, number] => [x, y, z]))
        return this.#skin(rings)
      }
      case 'pocket': {
        const { w, d, r, rb, z, h } = n, secs: Section[] = []
        if (rb > 0.01) {
          const k = steps(rb, Math.PI / 2)
          for (let i = 0; i < k; i++) {
            const a = (i / k) * Math.PI / 2, inset = rb * (1 - Math.sin(a))
            secs.push({ w: w - 2 * inset, d: d - 2 * inset, r: r - inset, z: z + rb * (1 - Math.cos(a)) })
          }
        }
        secs.push({ w, d, r, z: z + (rb > 0.01 ? rb : 0) }, { w, d, r, z: z + h })
        return this.#rings(n.x, n.y, secs)
      }
      case 'cone': {
        const c = this.#k(M.cylinder(n.h, n.r1, n.r2, circle(Math.max(n.r1, n.r2))))
        return this.#k(c.translate(n.x, n.y, n.z))
      }
      case 'prism': {
        const e = this.#k(this.#section(n.loops).extrude(n.h))
        const a = n.at
        // Column-major 4x4: profile u, profile v, sweep, offset.
        const m = n.axis === 'x' ? [0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, a, 0, 0, 1]
          : n.axis === 'y' ? [1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, a, 0, 1]
          : [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, a, 1]
        return this.#k(e.transform(m as never))
      }
      case 'turn': {
        const p = flatten(n.outline), s = this.#k(this.#k(this.#w.CrossSection.evenOdd([p])).revolve(circle(Math.max(...p.map(q => q[0])))))
        return this.#k(s.translate(n.x, n.y, 0))
      }
      case 'flare': {
        const { w, d, r, e, z } = n, k = steps(e, Math.PI / 2), secs: Section[] = []
        const at = (g: number, h: number) => secs.push({ w: w + 2 * g, d: d + 2 * g, r: r + g, z: z + h })
        at(0, -e)
        for (let i = 0; i <= k; i++) { const a = (i / k) * Math.PI / 2; at(e * (1 - Math.cos(a)), 0.03 - e + e * Math.sin(a)) }
        // A step this small keeps every ring a little wider than the last.
        at(e + 0.4, 0.031); at(e + 0.4, 1)
        return this.#rings(n.x, n.y, secs)
      }
      case 'thread': return this.#thread(n)
      case 'fuse': return this.#k(M.union(n.items.map(i => this.solid(i))))
      case 'cut': return this.#k(M.difference([this.solid(n.base), ...n.tools.map(t => this.solid(t))]))
      case 'common': {
        // A rim and the body under it are two halves of one shape.
        const key = JSON.stringify(n.a), a = this.#made.get(key) ?? this.solid(n.a)
        this.#made.set(key, a)
        return this.#k(a.intersect(this.solid(n.b)))
      }
      case 'at': {
        const s = this.solid(n.item)
        return this.#k(M.union(n.at.map(p => this.#k(s.translate(p)))))
      }
      case 'place': {
        const m = n.m
        return this.#k(this.solid(n.item).transform([m[0], m[4], m[8], 0, m[1], m[5], m[9], 0, m[2], m[6], m[10], 0, m[3], m[7], m[11], 1] as never))
      }
    }
  }

  mesh(s: Manifold): MeshData {
    const m = this.#k(s.calculateNormals(35)).getMesh()
    const n = m.numProp, count = m.vertProperties.length / n
    const positions = new Float32Array(count * 3), normals = new Float32Array(count * 3)
    for (let i = 0; i < count; i++) for (let k = 0; k < 3; k++) {
      positions[i * 3 + k] = m.vertProperties[i * n + k]
      normals[i * 3 + k] = m.vertProperties[i * n + 3 + k]
    }
    return { positions, normals, indices: m.triVerts.slice() }
  }

  /** The bare closed mesh that goes into print files. */
  bare(s: Manifold): { positions: Float32Array; indices: Uint32Array } {
    const m = s.getMesh(), n = m.numProp, count = m.vertProperties.length / n, positions = new Float32Array(count * 3)
    for (let i = 0; i < count; i++) for (let k = 0; k < 3; k++) positions[i * 3 + k] = m.vertProperties[i * n + k]
    return { positions, indices: m.triVerts.slice() }
  }

  join(a: Manifold, b: Manifold): Manifold { return this.#k(a.add(b)) }
  overlap(a: Manifold, b: Manifold): number { return this.#k(a.intersect(b)).volume() }

  /** Reads back a mesh and says whether it is closed. Used on exported files. */
  closed(positions: Float32Array, indices: Uint32Array): { ok: boolean; status: string; volume: number } {
    try {
      const mesh = new this.#w.Mesh({ numProp: 3, vertProperties: positions, triVerts: indices })
      mesh.merge()
      const s = this.#k(new this.#w.Manifold(mesh)), status = s.status() as unknown as string
      return { ok: status === 'NoError' && !s.isEmpty(), status, volume: s.volume() }
    } catch (e) {
      return { ok: false, status: String((e as { message?: string }).message ?? e), volume: 0 }
    }
  }

  #section(loops: Loop[]): CrossSection {
    return this.#k(this.#w.CrossSection.evenOdd(loops.map(l => flatten(l))))
  }

  /** A groove wound past both ends, then cut level. */
  #thread(n: Extract<Node, { op: 'thread' }>): Manifold {
    const { r, root, wide, narrow, pitch } = n, M = this.#w.Manifold, per = circle(Math.max(r, root)), out = Math.sign(r - root)
    // The flanks carry on a little past the cylinder, whose flat pieces would otherwise graze it.
    const past = 0.08, lap = past * (wide - narrow) / Math.abs(r - root), cover = r + out * past
    const from = Math.floor((n.z - n.at) / pitch) - 1, to = Math.ceil((n.z + n.h - n.at) / pitch) + 1, k = (to - from) * per
    const v = new Float32Array((k + 1) * 12), t: number[] = []
    // Clockwise seen from +y at the start, so the faces look outward either way round.
    const ring = [[cover, -wide - lap], [cover, wide + lap], [root, narrow], [root, -narrow]]
    if (out < 0) ring.reverse()
    for (let i = 0; i <= k; i++) {
      const a = 2 * Math.PI * (i % per) / per, z = n.at + (from + i / per) * pitch
      ring.forEach(([q, h], j) => v.set([n.x + q * Math.cos(a), n.y + q * Math.sin(a), z + h], i * 12 + j * 3))
      if (i < k) for (let j = 0; j < 4; j++) { const p = i * 4 + j, q = i * 4 + (j + 1) % 4; t.push(p, p + 4, q, q, p + 4, q + 4) }
    }
    const e = k * 4
    t.push(0, 1, 2, 0, 2, 3, e, e + 2, e + 1, e, e + 3, e + 2)
    const wound = this.#k(new M(new this.#w.Mesh({ numProp: 3, vertProperties: v, triVerts: new Uint32Array(t) }))), R = Math.max(r, root) + 5
    return this.#k(wound.intersect(this.#k(this.#k(M.cylinder(n.h, R, R, 16)).translate(n.x, n.y, n.z))))
  }

  #rings(x: number, y: number, secs: Section[]): Manifold {
    const k = steps(Math.max(...secs.map(s => s.r)), Math.PI / 2)
    return this.#skin(secs.map(s => {
      const ring: [number, number, number][] = []
      const hx = s.w / 2 - s.r, hy = s.d / 2 - s.r
      for (const [q, sx, sy] of [[0, 1, 1], [1, -1, 1], [2, -1, -1], [3, 1, -1]]) for (let i = 0; i <= k; i++) {
        const a = (q + i / k) * Math.PI / 2
        ring.push([x + sx * hx + s.r * Math.cos(a), y + sy * hy + s.r * Math.sin(a), s.z])
      }
      return ring
    }))
  }

  /** Closed solid through rings of points that go round the same way. */
  #skin(rings: [number, number, number][][]): Manifold {
    const per = rings[0].length, v = new Float32Array(rings.flat(2)), t: number[] = []
    for (let i = 1; i < per - 1; i++) t.push(0, i + 1, i)
    for (let s = 0; s < rings.length - 1; s++) for (let i = 0; i < per; i++) {
      const a = s * per + i, b = s * per + (i + 1) % per
      t.push(a, b, b + per, a, b + per, a + per)
    }
    const top = (rings.length - 1) * per
    for (let i = 1; i < per - 1; i++) t.push(top, top + i, top + i + 1)
    return this.#k(new this.#w.Manifold(new this.#w.Mesh({ numProp: 3, vertProperties: v, triVerts: new Uint32Array(t) })))
  }
}

/** Circle through three points, with the signed sweep from a to b past m. */
export function arcOf(a: P2, m: P2, b: P2) {
  const d = 2 * (a[0] * (m[1] - b[1]) + m[0] * (b[1] - a[1]) + b[0] * (a[1] - m[1]))
  const s = (p: P2) => p[0] * p[0] + p[1] * p[1]
  const c: P2 = [(s(a) * (m[1] - b[1]) + s(m) * (b[1] - a[1]) + s(b) * (a[1] - m[1])) / d, (s(a) * (b[0] - m[0]) + s(m) * (a[0] - b[0]) + s(b) * (m[0] - a[0])) / d]
  const at = (p: P2) => Math.atan2(p[1] - c[1], p[0] - c[0]), T = 2 * Math.PI
  const from = at(a), ccw = (x: number) => ((x - from) % T + T) % T
  const full = ccw(at(b)), sweep = ccw(at(m)) < full ? full : full - T
  return { c, r: Math.hypot(a[0] - c[0], a[1] - c[1]), from, sweep }
}

/** Flat pieces each curve of an outline needs. */
function sweeps(l: Loop): number[] {
  let a = l.start
  return l.segs.map(s => { const b = 'line' in s ? s.line : s.arc[1], from = a; a = b; if ('line' in s) return 1; const { r, sweep } = arcOf(from, s.arc[0], b); return steps(r, Math.abs(sweep)) })
}

function flatten(l: Loop, pieces?: number[]): P2[] {
  const out: P2[] = [l.start]
  for (const [j, s] of l.segs.entries()) {
    const a = out[out.length - 1]
    if ('line' in s) out.push(s.line)
    else {
      const { c, r, from, sweep } = arcOf(a, s.arc[0], s.arc[1]), k = pieces?.[j] ?? steps(r, Math.abs(sweep))
      for (let i = 1; i < k; i++) out.push([c[0] + r * Math.cos(from + sweep * i / k), c[1] + r * Math.sin(from + sweep * i / k)])
      out.push(s.arc[1])
    }
  }
  return out
}
