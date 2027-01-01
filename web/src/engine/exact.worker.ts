import { OcctKernel } from 'occt-wasm'
import { serve } from './remote.ts'
import { SolidEngine, type Facts, type Group } from './solid.ts'
import type { Part, Shown } from './types.ts'

let ready: Promise<SolidEngine> | undefined
const engine = () => ready ??= (async () => {
  const at = (f: string) => new URL(`/occt/${f}`, self.location.origin).href
  const { default: createModule } = await import(/* @vite-ignore */ at('occt-wasm.js'))
  return new SolidEngine(await OcctKernel.init({ createModule, wasm: at('occt-wasm.wasm') }))
})()

export interface Exact extends Shown { facts: Facts }
export interface Exported { step: string; back: Facts; parts: { facts: Facts }[] }

serve({
  async build({ parts }: { parts: Part[] }) {
    const e = await engine(), t = performance.now()
    try {
      const shown: Exact[] = parts.map(p => {
        const s = e.build(p.node), facts = e.facts(s), mesh = e.mesh(s)
        return { name: p.name, role: p.role, zone: p.zone, count: p.count, copies: p.copies, mesh, edges: e.edges(s), volume: facts.volume, facts, color: p.color, bed: p.bed, motion: p.motion }
      })
      return { result: { shown, ms: performance.now() - t } }
    } finally { e.clear() }
  },
  async export({ parts }: { parts: Part[] }) {
    const e = await engine()
    try {
      const shapes = parts.map(p => e.build(p.node)), { text, back } = e.step(shapes)
      const result: Exported = { step: text, back, parts: shapes.map(s => ({ facts: e.facts(s) })) }
      return { result }
    } finally { e.clear() }
  },
  /** One STEP file with every design in each of its places. */
  async assemble({ groups }: { groups: Group[] }) {
    const e = await engine()
    try { return { result: e.assemble(groups) } } finally { e.clear() }
  },
})
