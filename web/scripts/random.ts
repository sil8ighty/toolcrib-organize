import type { Bin, Design, Rack, ToolSet } from '../src/engine/types.ts'
import { fromSet } from '../src/state.ts'

export function dice(seed: number): () => number {
  let a = seed * 2654435761 >>> 0
  const r = () => { a = a + 0x6D2B79F5 >>> 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296 }
  r(); r()
  return r
}

/** A random design from a seed. The same seed always gives the same one. */
export function random(seed: number, bin: Bin, rack: Rack, sets: ToolSet[]): Design {
  const r = dice(seed)
  const num = (lo: number, hi: number) => +(lo + r() * (hi - lo)).toFixed(2), int = (lo: number, hi: number) => lo + Math.floor(r() * (hi - lo + 1))
  const yes = (p = 0.5) => r() < p, one = <T,>(l: readonly T[]) => l[int(0, l.length - 1)]
  const base = { ...bin.base, kind: yes(0.7) ? 'grid' as const : 'flat' as const, half: yes(0.2), light: yes(0.25), magnets: yes(), screws: yes(0.3), clearance: yes(0.8) ? 0.5 : num(0, 1), over: [0, 0, 0, 0].map(() => yes(0.15) ? num(1, 42) : 0) as [number, number, number, number] }
  const words = ['M3', 'M4 x 10', '1/4-20', 'Washers', 'Q & A', '5/16"', '#8', '']
  const rim = { rim_on: yes(0.4), rim_color: one(['#e8702a', '#2f6fb5']), rim_h: yes(0.8) ? num(1, 8) : num(8, 60) }
  if (yes(0.5)) {
    const cols = Array.from({ length: int(1, 4) }, () => yes(0.7) ? 1 : num(0.5, 3)), rows = Array.from({ length: int(1, 3) }, () => 1)
    const b: Bin = {
      ...bin, ...rim, base, nx: int(1, 6) / 2, ny: int(1, 6) / 2, width: num(30, 160), depth: num(30, 160), units: int(2, 12), custom_height: yes(0.2), height: num(15, 90),
      wall: num(0.8, 2.6), floor: num(0.6, 3), corner: num(0.5, 3.75), fillet: num(0, 5), lip: yes(0.7) ? 'stack' : 'none',
      cols, rows, divider: num(0.8, 3), divider_drop: yes(0.7) ? 0 : num(1, 15), removable: yes(0.25), scoop: yes(0.7), scoop_r: yes() ? 0 : num(2, 40), scoop_flush: yes(), slope: yes(0.7) ? 0 : int(1, 30),
      tab: one(['none', 'full', 'left', 'center', 'right']), tab_depth: num(8, 20), tab_width: num(10, 50), tab_angle: int(30, 70), labels: Array.from({ length: 12 }, () => one(words)), label_style: one(['raised', 'top', 'engraved', 'inlay']), label_size: num(4, 9),
      cutouts: [yes(0.2), yes(0.2), yes(0.2), yes(0.2)], cutout_width: num(0.2, 0.8), cutout_depth: num(5, 40), vents: yes(0.2), vent_size: num(5, 15), lid: one(['none', 'none', 'flat', 'stack']), lid_fit: num(0.1, 0.5), edge: one(['sharp', 'chamfer', 'round']), edge_size: num(0.2, 3),
    }
    b.front = yes(0.3) ? one(['BOLTS', 'M3 / M4', 'Q-tips']) : ''; b.front_size = num(4, 30)
    if (yes(0.35)) { b.open_front = true; b.front_h = yes() ? 0 : num(6, 50); b.front_run = yes() ? 0 : num(10, 90); b.card = yes(0.6); b.card_text = one(words) }
    b.grip = yes(0.25)
    if (yes(0.5)) b.merge = Array.from({ length: int(1, 2) }, () => { const i = int(0, cols.length - 1), j = int(0, rows.length - 1); return [i, j, int(i, 3), int(j, 2)] })
    return { kind: 'bin', ...b }
  }
  const kind = one(['socket', 'wrench', 'wrench', 'collet', 'cutter', 'cutter', 'cutter']), s = one(sets.filter(s => s.kind === kind)), full = fromSet(s, rack), from = int(0, Math.max(0, full.sizes.length - 3))
  const k: Rack = {
    ...full, ...rim, base, sizes: full.sizes.slice(from, from + int(2, 12)), lines: int(1, 3), small_first: yes(), fit: num(0.1, 1.5), gap: num(1, 10), seat: num(6, 25), step: yes() ? 0 : num(2, 20),
    hex: yes() ? 'up' : 'down', hold_magnet: yes(0.3), label_style: one(['raised', 'top', 'engraved', 'inlay', 'none']), label_size: num(3, 8), label_turn: one(['auto', 'across', 'along']),
    edge: one(['sharp', 'chamfer', 'round']), edge_size: num(0.2, 3), lean: one(['none', 'all', 'long']), lean_deg: int(5, 65), lean_over: yes() ? 0 : num(120, 260), lean_fit: yes() ? 0 : num(20, 70),
    ...(kind === 'cutter' ? { hold: one(['lay', 'lay', 'case', 'stand']), cutter: one(['mill', 'ball', 'chamfer', 'drill']), sunk: num(0.2, 0.95), tip_up: yes(0.7), finger: yes(0.7) ? 0 : num(5, 60), title: one(['', '', 'FLAT-END', 'Drills #1-60']), by_group: yes(), wrap: yes() ? 0 : int(2, 12), label_each: yes(0.3) } : {}),
  }
  // Shops keep several of a size, and sometimes one size in two lengths.
  if (kind === 'cutter' && yes(0.6)) {
    k.sizes = k.sizes.slice(0, 4).map(r => ({ ...r, qty: int(1, 9) }))
    if (yes()) k.sizes.push({ ...k.sizes[0], pins: { ...k.sizes[0].pins, length: { v: (k.sizes[0].pins.length?.v ?? 60) * num(0.8, 1.6) } }, qty: int(1, 6) })
  }
  if (yes(0.4)) k.width = num(60, 320)
  if (yes(0.25)) k.depth = num(40, 260)
  k.drain = yes(0.3); k.drain_d = num(2, 12); k.sit = num(0.3, 0.75); k.label_back = yes(0.3); k.label_len = yes(0.3); k.rail = yes(0.7) ? 0 : num(9, 30)
  if (kind === 'wrench') k.ends = one(['combo', 'combo', 'open', 'box'])
  if (kind === 'cutter' && yes(0.4)) k.cutter = one(['spot', 'reamer', 'tap'])
  if ((kind === 'socket' || kind === 'collet') && yes(0.3)) k.title = one(['3/8 DRIVE', 'ER20'])
  if (kind !== 'cutter' && yes(0.3)) k.sizes = k.sizes.map(r => ({ ...r, qty: int(1, 3) }))
  return { kind: s.kind, ...k }
}
