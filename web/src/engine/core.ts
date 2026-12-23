import type { Arranged, Bin, Block, Design, Drawer, Fit, Four, Moved, NewBin, Note, Output, P2, Piece, Plan, Rack, Rect, Spot, Stretch, ToolSet } from './types.ts'

interface Exports {
  memory: WebAssembly.Memory
  core_alloc(len: number): number
  core_free(ptr: number, len: number): void
  core_call(ptr: number, len: number): bigint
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

  build(design: Design): Output { return this.#call({ cmd: 'build', design }) }
  defaults(): { bin: Bin; rack: Rack; drawer: Drawer } { return this.#call({ cmd: 'defaults' }) }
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
}
