// Photo work off the page's own thread. It keeps the open photo, so only
// questions and answers go back and forth.
import coreUrl from '../assets/core.wasm?url'
import { Core } from './core.ts'
import { serve } from './remote.ts'
import type { Found, P2, PhotoView, Quad, Rect } from './types.ts'

const ready = fetch(coreUrl).then(r => r.arrayBuffer()).then(b => Core.load(b))
let photo: { rgba: Uint8Array; w: number; h: number } | null = null
const open = () => { if (!photo) throw new Error('Open the photo again.'); return photo }

serve({
  async load({ rgba, w, h }: { rgba: ArrayBuffer; w: number; h: number }) { await ready; photo = { rgba: new Uint8Array(rgba), w, h }; return { result: true } },
  async find({ inside, skip, sense, marks }: { inside: P2[]; skip: P2[][]; sense: number; marks: ArrayBuffer | null }) {
    const core = await ready, { rgba, w, h } = open(), ask = { w, h, inside, skip, sense, marks: !!marks }
    return { result: core.look<Found>({ cmd: 'find', ask }, rgba, ...(marks ? [new Uint8Array(marks)] : [])).value }
  },
  async settle({ pts }: { pts: Quad }) { const core = await ready, { rgba, w, h } = open(); return { result: core.look<Quad>({ cmd: 'settle', w, h, pts }, rgba).value } },
  /** One tool cut out of the photo, straightened. */
  async lift(q: { view: PhotoView; at: P2; turn: number; up: number; area: Rect; fine: number }) {
    const core = await ready, { rgba, w, h } = open(), { value: [ow, oh], data } = core.look<P2>({ cmd: 'lift', w, h, view: q.view, at: q.at, turn: q.turn, up: q.up, area: q.area, fine: q.fine }, rgba)
    return { result: { w: ow, h: oh, data }, move: [data.buffer as ArrayBuffer] }
  },
})
