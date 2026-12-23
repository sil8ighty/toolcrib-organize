// Loads the same engines the browser uses, for checks that run in Node.
import { readFileSync } from 'node:fs'
import Module from 'manifold-3d'
import { OcctKernel } from 'occt-wasm'
import { Core } from '../src/engine/core.ts'
import { MeshEngine } from '../src/engine/mesh.ts'
import { SolidEngine } from '../src/engine/solid.ts'

export async function engines(solid = true) {
  const core = await Core.load(readFileSync(new URL('../src/assets/core.wasm', import.meta.url)))
  const wasm = await Module()
  wasm.setup()
  return { core, mesh: new MeshEngine(wasm), solid: solid ? new SolidEngine(await OcctKernel.init()) : (null as never) }
}
