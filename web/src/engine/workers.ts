import { Remote } from './remote.ts'

export const mesher = new Remote(() => new Worker(new URL('./mesh.worker.ts', import.meta.url), { type: 'module' }))
export const exacter = new Remote(() => new Worker(new URL('./exact.worker.ts', import.meta.url), { type: 'module' }))
