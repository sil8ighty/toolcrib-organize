import type { Arranged, Bin, Block, Board, Boxed, Design, Drawer, Fit, Foam, FoamItem, Four, Known, Lens, Moved, NewBin, Note, Output, P2, P3, Part, PhotoView, Piece, Plan, Rack, Rect, Samples, Spot, Stretch, ToolSet, Traced } from './types.ts'

interface Exports {
  memory: WebAssembly.Memory
  core_alloc(len: number): number
  core_free(ptr: number, len: number): void
  core_call(ptr: number, len: number): bigint
  core_look(ptr: number, len: number): bigint
}

/** The Rust core. Text in, text out; no shared state. */
export class Core {
  #x: Exports
  private constructor(x: Exports) { this.#x = x }

  static async load(bytes: BufferSource): Promise<Core> {
    const { instance } = await WebAssembly.instantiate(bytes, {})
    return new Core(instance.exports as unknown as Exports)
  }

  #call<T>(request: object): T {
    const x = this.#x
    const input = new TextEncoder().encode(JSON.stringify(request))
    const at = x.core_alloc(input.length)
    new Uint8Array(x.memory.buffer, at, input.length).set(input)
    const packed = x.core_call(at, input.length)
    x.core_free(at, input.length)
    const ptr = Number(packed >> 32n), len = Number(packed & 0xffffffffn)
    const reply = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, ptr, len)))
    x.core_free(ptr, len)
    if ('error' in reply) throw new Error(reply.error)
    return reply.ok
  }

  /** For requests that come with a picture. Used by the photo worker. */
  look<T>(request: object, ...data: Uint8Array[]): { value: T; data: Uint8Array } {
    const x = this.#x, head = new TextEncoder().encode(JSON.stringify(request)), size = 4 + head.length + data.reduce((n, d) => n + d.length, 0)
    const at = x.core_alloc(size), into = new Uint8Array(x.memory.buffer, at, size)
    new DataView(x.memory.buffer).setUint32(at, head.length, true); into.set(head, 4)
    let o = 4 + head.length
    for (const d of data) { into.set(d, o); o += d.length }
    const packed = x.core_look(at, size)
    x.core_free(at, size)
    const ptr = Number(packed >> 32n), len = Number(packed & 0xffffffffn), out = new Uint8Array(x.memory.buffer, ptr, len).slice()
    x.core_free(ptr, len)
    const n = new DataView(out.buffer).getUint32(0, true), reply = JSON.parse(new TextDecoder().decode(out.subarray(4, 4 + n)))
    if ('error' in reply) throw new Error(reply.error)
    return { value: reply.ok, data: out.slice(4 + n) }
  }

  build(design: Design | ({ kind: 'box' } & Boxed)): Output { return this.#call({ cmd: 'build', design }) }
  /** The most cutters of one row that go in the holder's width and depth. 0 when none do. */
  most(rack: Rack, row: number): number { return this.#call({ cmd: 'most', rack, row }) }
  defaults(): { bin: Bin; rack: Rack; drawer: Drawer; foam: Foam; box: Boxed } { return this.#call({ cmd: 'defaults' }) }
  /** Fonts, textures and outlines to pick from, drawn small. */
  samples(): Samples { return this.#call({ cmd: 'samples' }) }
  tools(): ToolSet[] { return this.#call({ cmd: 'tools' }) }
  /** Text such as "3/8", ".375 in" or "9.5mm" as millimetres. */
  length(text: string, unit: 'mm' | 'in'): number { return this.#call({ cmd: 'length', text, unit }) }
  /** What a size measures, also for drills named #7 or F. */
  nominal(size: string, system: 'mm' | 'in'): number { return this.#call({ cmd: 'nominal', size, system }) }
  plan(drawer: Drawer, items: Block[]): Plan { return this.#call({ cmd: 'plan', drawer, items }) }
  plates(drawer: Drawer, bed: P2): { pieces: Piece[]; notes: Note[] } { return this.#call({ cmd: 'plates', drawer, bed }) }
  /** The nearest place an organizer can really go. */
  snap(drawer: Drawer, items: Block[], item: Block): Spot { return this.#call({ cmd: 'snap', drawer, items, item }) }
  /** The first open place for a new organizer. */
  spot(drawer: Drawer, items: Block[], item: Block): Spot | null { return this.#call({ cmd: 'spot', drawer, items, item }) }
  fill(drawer: Drawer, items: Block[], want: P2, clearance: number): NewBin[] { return this.#call({ cmd: 'fill', drawer, items, want, clearance }) }
  trays(drawer: Drawer, items: Block[], longest: number): NewBin[] { return this.#call({ cmd: 'trays', drawer, items, longest }) }
  /** Moves some sides of one bin, and says what else gave way or followed. */
  stretch(drawer: Drawer, items: Block[], ask: Stretch): Moved[] { return this.#call({ cmd: 'stretch', drawer, items, ask }) }
  /** A new outline dragged between two points, or null if it starts on something. */
  draw(drawer: Drawer, items: Block[], from: P2, to: P2, clearance: number, step: number): Rect | null { return this.#call({ cmd: 'draw', drawer, items, from, to, clearance, step }) }
  /** The open space around a point, no bigger than the printer can make. */
  room(drawer: Drawer, items: Block[], at: P2, clearance: number, bed: P2): Rect | null { return this.#call({ cmd: 'room', drawer, items, at, clearance, bed }) }
  /** Moves an organizer this far. With `link` the others make room for it. */
  arrange(drawer: Drawer, items: Block[], id: string, by: P2, link: boolean): Arranged { return this.#call({ cmd: 'arrange', drawer, items, id, by, link }) }
  /** The outline taken on to the drawer wall, on sides that end at the last cell. */
  wall(drawer: Drawer, items: Block[], item: Block, sides: Four): Rect { return this.#call({ cmd: 'wall', drawer, items, item, sides }) }
  fit(drawer: Drawer, at: Rect, half: boolean, clearance: number): Fit | null { return this.#call({ cmd: 'fit', drawer, at, half, clearance }) }
  /** What changes when the drawer changes size. */
  carry(drawer: Drawer, next: Drawer, items: Block[], bed: P2): Moved[] { return this.#call({ cmd: 'carry', drawer, next, items, bed }) }
  /** The most open space one organizer can grow into. */
  grow(drawer: Drawer, items: Block[], id: string): Rect | null { return this.#call({ cmd: 'grow', drawer, items, id }) }
  /** Bins of any size that fill all open space in a drawer without a plate. */
  cover(drawer: Drawer, items: Block[], want: P2, bed: P2): Rect[] { return this.#call({ cmd: 'cover', drawer, items, want, bed }) }
  sizes(text: string, system: 'mm' | 'in'): string[] { return this.#call({ cmd: 'sizes', text, system }) }
  /** Pockets, labels and warnings of a foam board. */
  foam(foam: Foam): Board { return this.#call({ cmd: 'foam', foam }) }
  /** Its solid parts: by color to look at, or whole to make. With `bed` it is split to fit a printer. */
  solid(foam: Foam, whole: boolean, bed: P2 | null): Part[] { return this.#call({ cmd: 'solid', foam, whole, bed }) }
  /** An open place for one more pocket: x, y and turn. */
  place(foam: Foam, item: FoamItem): P3 | null { return this.#call({ cmd: 'place', foam, item }) }
  /** New places for everything, and what did not go in. */
  pack(foam: Foam): { items: FoamItem[]; left: string[] } { return this.#call({ cmd: 'pack', foam }) }
  sheet(foam: Foam, format: 'dxf' | 'svg' | 'pdf', inch: boolean, only: string | null = null): string { return this.#call({ cmd: 'sheet', foam, format, inch, only }) }
  /** Scale and camera from something of known size in a photo. */
  view(known: Known, lens: Lens): PhotoView { return this.#call({ cmd: 'view', known, lens }) }
  shape(view: PhotoView, pts: P2[], thick: number, tol: number, straight = false): Traced { return this.#call({ cmd: 'shape', view, pts, thick, tol, straight }) }
}
