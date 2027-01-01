import Module from 'manifold-3d'
import wasmUrl from 'manifold-3d/manifold.wasm?url'
import { weld, type Printed } from './files.ts'
import { MeshEngine } from './mesh.ts'
import { serve } from './remote.ts'
import type { Part, Reference, Shown } from './types.ts'

const ready = Module({ locateFile: () => wasmUrl }).then(w => { w.setup(); return new MeshEngine(w) })
const buffers = (s: Shown[]) => s.flatMap(x => [x.mesh.positions.buffer, x.mesh.normals.buffer, x.mesh.indices.buffer]) as ArrayBuffer[]

serve({
  async build({ parts, refs }: { parts: Part[]; refs: Reference[] }) {
    const e = await ready
    try {
      const solids = parts.map(p => ({ p, s: e.solid(p.node) }))
      const shown: Shown[] = solids.map(({ p, s }) => {
        if (String(s.status()) !== 'NoError' || s.isEmpty()) throw new Error(`${p.name} could not be built`)
        return { name: p.name, role: p.role, zone: p.zone, count: p.count, copies: p.copies, mesh: e.mesh(s), volume: s.volume(), color: p.color, bed: p.bed, motion: p.motion }
      })
      // Every tool is pushed into its place and the overlap measured.
      const clash: { row: number; volume: number }[] = []
      for (const r of refs) {
        const t = e.solid(r.node)
        shown.push({ name: r.name, role: 'tool', count: 1, row: r.row, mesh: e.mesh(t), volume: t.volume() })
        const hit = solids.filter(x => x.p.role === 'print' || x.p.role === 'rim').reduce((v, x) => v + e.overlap(x.s, t), 0)
        if (hit > 0.05) clash.push({ row: r.row, volume: hit })
      }
      return { result: { shown, clash }, move: buffers(shown) }
    } finally { e.clear() }
  },
  /** Meshes for print files, each read back the way a slicer would. */
  async print({ parts }: { parts: Part[] }) {
    const e = await ready
    try {
      const result: Printed[] = parts.map(p => { const mesh = weld(e.bare(e.solid(p.node))); return { mesh, check: e.closed(mesh.positions, mesh.indices) } })
      return { result, move: result.flatMap(r => [r.mesh.positions.buffer, r.mesh.indices.buffer]) as ArrayBuffer[] }
    } finally { e.clear() }
  },
})
