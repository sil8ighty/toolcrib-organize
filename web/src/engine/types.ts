// Mirrors core/src/recipe.rs, bin.rs and tools.rs.
export type P2 = [number, number]
export type P4 = [number, number, number, number]
export type P3 = [number, number, number]
export type Seg = { line: P2 } | { arc: [P2, P2] }
export interface Loop { start: P2; segs: Seg[] }
export interface Section { w: number; d: number; r: number; z: number }
export type Axis = 'x' | 'y' | 'z'
export type Node =
  | { op: 'stack'; x: number; y: number; secs: Section[] }
  | { op: 'loft'; secs: [number, Loop][] }
  | { op: 'pocket'; x: number; y: number; z: number; w: number; d: number; h: number; r: number; rb: number }
  | { op: 'cone'; x: number; y: number; z: number; r1: number; r2: number; h: number }
  | { op: 'prism'; axis: Axis; at: number; h: number; loops: Loop[] }
  | { op: 'turn'; x: number; y: number; outline: Loop }
  | { op: 'flare'; x: number; y: number; z: number; w: number; d: number; r: number; e: number }
  | { op: 'thread'; x: number; y: number; z: number; h: number; r: number; root: number; wide: number; narrow: number; pitch: number; at: number }
  | { op: 'fuse'; items: Node[] }
  | { op: 'cut'; base: Node; tools: Node[] }
  | { op: 'common'; a: Node; b: Node }
  | { op: 'at'; item: Node; at: P3[] }
  | { op: 'place'; item: Node; m: number[] }

export type Role = 'print' | 'foam' | 'rim' | 'label' | 'divider' | 'lid' | 'card' | 'plate' | 'part'
/** A turn in degrees about an axis through a point, with a climb, in one stretch of opening. */
export interface Motion { at: P3; axis: 'x' | 'y' | 'z'; turn: number; rise: number; span: P2 }
/** A section that can have its own color. Mirrors ZONES in core/src/colors.rs. */
export type Zone = 'body' | 'base' | 'rim' | 'lid' | 'text' | 'pattern' | 'drawer' | 'pull' | 'bucket' | 'latch' | 'divider' | 'card' | 'plate' | 'link' | 'hook'
/** Colors by section. One that isn't here looks like the body. `base_h` is how far up the base's color goes, 0 for the usual. */
export interface Painted { colors: Partial<Record<Zone, string>>; base_h: number }
export interface Part { name: string; role: Role; zone: Zone; count: number; copies: P3[]; node: Node; color?: string; bed?: number[]; motion?: Motion }
export interface Reference { name: string; row: number; node: Node }
export interface Note { level: 'warn' | 'info'; text: string; rows?: number[] }
export type Source = 'measured' | 'published' | 'between' | 'held' | 'estimated'
export interface Cell { v: number; s: Source }
export interface ResolvedRow { size: string; label: string; nominal: number; dims: Record<string, Cell> }
export interface Output { parts: Part[]; refs: Reference[]; rows: ResolvedRow[]; size: P3; reach: Rect; top: number; swap: number | null; rim: number | null; /** Where the colored base ends. */ base: number | null; /** Sections here that can have a color. */ zones: Zone[]; notes: Note[]; /** Where others like it go beside it. */ nest?: { at: P3; turn: boolean }[] }
/** Left, front, right, back. */
export type Rect = [number, number, number, number]

/** The top few millimetres in a color of their own. */
export interface Rim { rim_on: boolean; rim_color: string; rim_h: number }
/** How it hangs on a wall. `cleat_t` is the thickness of cleat boards, the next two are a pegboard's thickness and hole, `slot_t` is a SKÅDIS board's thickness, and the last two are the pockets for magnets in the back. */
export interface Hang { hang: 'none' | 'screws' | 'cleat' | 'peg' | 'skadis' | 'opengrid' | 'magnets'; cleat_t: number; board_t: number; peg_d: number; slot_t: number; steel_d: number; steel_h: number }
/** Pockets for magnets that are glued in, a little wider and deeper than the magnets. */
export interface Glue { magnets: boolean; magnet_d: number; magnet_h: number }
export interface Base extends Glue {
  kind: 'grid' | 'flat'; pitch: number; clearance: number; half: boolean; light: boolean
  screws: boolean; screw_d: number
  /** How far the body reaches past its cells: left, front, right, back. */
  over: Rect
}
/** A pattern pressed into the outside walls. */
export interface Texture { kind: 'none' | 'ribs' | 'bands' | 'diagonal' | 'diamond' | 'hex' | 'triangle' | 'square' | 'brick' | 'herring' | 'weave' | 'chevron' | 'cubes' | 'tread' | 'pills' | 'studs'; size: number; depth: number }
export type OutlineKind = 'round' | 'oval' | 'rect' | 'hexagon' | 'octagon' | 'half' | 'triangle'
/** Small drawings to pick by. `ratio` is the depth a regular one has for its width. */
export interface Samples {
  fonts: { id: string; name: string; w: number; d: string }[]
  textures: { id: Texture['kind']; name: string; d: string }[]
  outlines: { id: OutlineKind; name: string; ratio: number; d: string }[]
  /** Usual hand tools: length, handle across and long, shaft, and the other end across, long and thick. */
  forms: { id: string; group: string; name: string; dims: number[] }[]
  /** Usual tools for a wall rail: across and deep where they go through, the same for what stays on top, and how far they hang. */
  rails: Stood[]
  /** Usual things for a stepped stand: across and deep in the hole, how deep it is, how wide above, and how long. */
  stands: Stood[]
}
/** A usual tool that stands or hangs, by the shape of its place. */
export interface Stood { id: string; group: string; name: string; shape: 'round' | 'blade' | 'pliers' | 'hammer' | 'wrench' | 'hex' | 'rect'; dims: number[] }
export interface Bin extends Rim, Painted, Hang {
  base: Base; nx: number; ny: number; width: number; depth: number; units: number; custom_height: boolean; height: number
  wall: number; floor: number; corner: number; fillet: number; lip: 'stack' | 'none'
  cols: number[]; rows: number[]; divider: number; /** Round cups, with their labels in the bottoms. */ cups: boolean;
  /** Compartments joined into one: first column and row, then last, counted from the front left. */
  merge: P4[]
  divider_drop: number; removable: boolean; divider_fit: number
  scoop: boolean; scoop_r: number; scoop_flush: boolean; slope: number
  tab: 'none' | 'full' | 'left' | 'center' | 'right'; tab_depth: number; tab_width: number; tab_angle: number
  labels: string[]; label_style: Label; label_size: number; font: string; front: string; front_size: number
  /** Text on the back, left and right. */
  sides: [string, string, string]; lid_text: string; lid_text_size: number
  open_front: boolean; front_h: number; front_run: number; card: boolean; card_text: string; grip: boolean
  texture: Texture; textured: [boolean, boolean, boolean, boolean]
  slots: boolean; slot_step: number; cradle: boolean; plates: string[]; plate_fit: number
  cutouts: [boolean, boolean, boolean, boolean]; cutout_width: number; cutout_depth: number
  vents: boolean; vent_size: number; lid: 'none' | 'flat' | 'stack'; lid_fit: number; edge: EdgeStyle; edge_size: number
}
export type EdgeStyle = 'sharp' | 'chamfer' | 'round'
/** 'top' is raised in a second color, 'inlay' is flush in a second color. */
export type Label = 'raised' | 'top' | 'inlay' | 'engraved' | 'none'
export interface Drawer extends Painted {
  width: number; depth: number; height: number; corner: number; gap: number; above: number
  grid: boolean; style: 'open' | 'floor' | 'magnets'; pitch: number; half: boolean; cols: number; rows: number
  align_x: 'left' | 'center' | 'right'; align_y: 'front' | 'center' | 'back'; fill: boolean
  magnet_d: number; magnet_h: number; screws: boolean
  /** Pockets for magnets underneath, in place of the screws. */
  under: boolean
}
/** An organizer as the drawer rules see it. x and y are its front left corner. */
export interface Block {
  id: string; name: string; w: number; d: number; top: number; reach: Rect; grid: boolean; half: boolean
  /** A bin, whose size can change to suit its neighbours. */
  soft: boolean
  pitch: number; clearance: number; over: Rect; x: number; y: number; turn: number
}
export interface Spot { x: number; y: number; turn: number; free: boolean }
/** An outline in the drawer: left, front, right, back. */
export interface Moved { id: string; at: Rect }
/** The moved organizer first, then every other one that changes. */
export interface Arranged { moved: Moved[]; ok: boolean }
/** Whole cells under an outline, and how far it reaches past them in the drawer. */
export interface Fit { cells: P2; over: Rect }
export type Four = [boolean, boolean, boolean, boolean]
export interface Stretch { id: string; to: Rect; sides: [boolean, boolean, boolean, boolean]; link: boolean; step: number }
export interface NewBin { w: number; d: number; x: number; y: number }
export interface Piece { parts: Part[]; size: P3; at: { x: number; y: number; turn: number }[] }
export interface Plan {
  cols: number[]; rows: number[]; origin: P2; plate: Rect | null; floor: number; used: number
  troubles: { id: string; level: 'warn' | 'info'; text: string }[]; notes: Note[]; strips: Rect[]; empty: number
}
export interface Pin { v: number; published?: boolean }
export interface Row { size: string; label?: string | null; pins: Record<string, Pin>; /** How many of them. */ qty?: number; /** The usual hand tool it is like. */ form?: string }
export interface Rack extends Rim, Painted, Hang {
  base: Base; system: 'mm' | 'in'; sizes: Row[]; lines: number; small_first: boolean
  fit: number; gap: number; seat: number; step: number; hex: 'up' | 'down'; points: number; drive: number
  hold_magnet: boolean; label_style: Label; label_size: number; font: string; label_turn: 'auto' | 'across' | 'along'
  edge: EdgeStyle; edge_size: number
  lean: 'none' | 'all' | 'long'; lean_deg: number; lean_over: number; lean_fit: number
  /** Which collets these are, such as ER20. */
  series: string
  /** Cutters lie, lie in their cases, or stand. Sockets can lie "down". Wrenches and hand tools can go in "blocks". */
  hold: 'lay' | 'case' | 'stand' | 'down' | 'blocks'; cutter: Cutter; sunk: number; tip_up: boolean; finger: number; title: string
  /** Cutters: a row for each group, the most in one row, and a label on every one. */
  by_group: boolean; wrap: number; label_each: boolean; label_len: boolean
  /** Outside size asked for, or 0 to suit the tools. */
  width: number; depth: number
  drain: boolean; drain_d: number; sit: number
  ends: 'combo' | 'open' | 'box'; label_back: boolean; rail: number
  /** Print a holder longer than `bed` in pieces. */
  split: boolean; bed: P2
  /** The most wrenches in one block, or 0 for as many as fit. */
  each: number
  /** Hand tools: every other one turned round, and a channel for fingers. */
  nest: boolean; trough: boolean
  /** Slanted racks: each divider's thickness, height and depth, and its notch. */
  fin: number; fin_h: number; fin_d: number; notch: boolean
}
/** What every box has for its outside. */
interface Dressed { outline: OutlineKind; corner: number; texture: Texture; font: string; text: string; text_size: number }
export interface Canister extends Dressed, Glue { across: number; depth: number; height: number; wall: number; floor: number; lid: number; pitch: number; fit: number; gasket: number; grip: boolean; lid_texture: boolean; lid_look: Texture | null; side: string; side_size: number }
export interface TipOut extends Dressed, Glue { width: number; depth: number; height: number; wall: number; tip: number; cells: number; join: boolean; mount: boolean }
export interface Case extends Dressed, Glue { width: number; depth: number; base: number; lid: number; wall: number; floor: number; cols: number; rows: number; screw: number; snap: number; lid_look: Texture | null; side: string; side_size: number }
export interface Chest extends Pick<Dressed, 'texture' | 'font' | 'text_size'>, Hang, Glue { nx: number; ny: number; drawers: number; tall: number; wall: number; cols: number; rows: number; feet: boolean; lip: boolean; labels: string[] }
export type Shape = 'canister' | 'tipout' | 'case' | 'chest'
/** A box that closes. It keeps the sizes of every shape. */
export interface Boxed extends Painted { shape: Shape; canister: Canister; tipout: TipOut; case: Case; chest: Chest }
export type Cutter = 'mill' | 'ball' | 'chamfer' | 'drill' | 'spot' | 'reamer' | 'tap'
export type Design = ({ kind: 'bin' } & Bin) | ({ kind: 'socket' | 'wrench' | 'collet' | 'cutter' | 'hand' | 'slant' | 'rail' | 'steps' } & Rack)

export interface ToolSet {
  id: string; kind: 'socket' | 'wrench' | 'collet' | 'cutter'; name: string; maker: string; series?: string; cutter?: Cutter; points: number; drive: number
  system: 'mm' | 'in'; source: string; read: string
  rows: { size: string; pn: string; dims: Record<string, number>; printed: Record<string, string> }[]
}

export interface MeshData { positions: Float32Array; normals: Float32Array; indices: Uint32Array }
export interface Shown { name: string; role: Role | 'tool' | 'plate'; zone?: Zone; count: number; copies?: P3[]; row?: number; mesh: MeshData; edges?: Float32Array; volume: number; color?: string; bed?: number[]; motion?: Motion }

// Mirrors core/src/foam.rs, photo.rs and trace.rs.
/** Closed outline: x, y and the bulge of the piece that follows. 0 is a line, 1 a half circle to the left. */
export type Outline = P3[]
export interface Form { kind: 'rect' | 'round' | 'slot'; w: number; l: number; r: number }
/** A shape that can be cut, centered on zero with its long side front to back. */
export interface FoamTool { id: string; name: string; outline: Outline; form: Form | null; thick: number; /** Its picture, and the millimetres that covers. */ pic?: { id: string; area: Rect } }
export interface FoamItem { id: string; tool: string; x: number; y: number; turn: number; flip: boolean; /** 0 cuts all the way through. */ depth: number; clear: number; grip: 'none' | 'both' | 'left' | 'right'; grip_d: number; grip_at: number }
export interface FoamLabel { id: string; text: string; of: string | null; x: number; y: number; turn: number; size: number }
export interface Foam {
  /** Left to right, front to back, and thickness. */
  w: number; d: number; h: number; corner: number; top: number; top_color: string; base_color: string
  make: 'foam' | 'print'; bit: number; web: number; label_depth: number; font?: string
  tools: FoamTool[]; items: FoamItem[]; labels: FoamLabel[]
  /** Room given to newly placed tools. */
  fit?: number
}
export interface FoamCut { id: string; depth: number; through: boolean; loops: Outline[]; tool: Outline; bounds: Rect }
export interface Board {
  cuts: FoamCut[]; levels: { depth: number; through: boolean; shapes: Outline[][] }[]
  labels: { id: string; loops: Outline[]; room: [number, number, number, number, number] }[]
  notes: { level: 'warn' | 'info'; text: string; ids: string[] }[]; web: number
}
export type Quad = [P2, P2, P2, P2]
export type Known =
  | { kind: 'coin'; at: P2; a: number; b: number; rot: number; d: number; t: number }
  | { kind: 'rect'; pts: Quad; w: number; l: number }
  | { kind: 'line'; pts: [P2, P2]; mm: number }
export interface Lens { w: number; h: number; f35: number | null; height: number | null }
export interface PhotoView { m: number[]; cam: P3; tilt: number; fine: number; error: number; sure: boolean; /** 1 when the typed shape of a sheet matches the photo. */ stretch: number }
export interface Traced { outline: Outline; at: P2; turn: number; length: number; width: number }
export interface Trace { pts: P2[]; area: number; clipped: boolean; /** Center, half axes, turn, and how far off an oval it is. */ oval: [number, number, number, number, number, number] }
export interface Found { pieces: Trace[]; quads: Quad[]; rough: number }
