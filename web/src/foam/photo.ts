// Opens photos, reads the lens from their notes, and lists things of known size.
import type { P2, Quad } from '../engine/types.ts'

export interface Photo { url: string; name: string; w: number; h: number; rgba: ArrayBuffer; f35: number | null }

/** Diameter and thickness in mm: US Mint, European Commission and Royal Mint figures, and catalog figures for Canada.
 * Only round coins, because the scale comes from the coin's area. */
export const coins: [string, string, number, number][] = [
  ['us25', 'US quarter', 24.26, 1.75], ['us1', 'US penny', 19.05, 1.52], ['us5', 'US nickel', 21.21, 1.95], ['us10', 'US dime', 17.91, 1.35], ['us50', 'US half dollar', 30.61, 2.15], ['us100', 'US dollar coin', 26.49, 2],
  ['ca25', 'Canadian quarter', 23.88, 1.58], ['ca200', 'Canadian toonie', 28, 1.8],
  ['eu100', '1 euro', 23.25, 2.33], ['eu200', '2 euro', 25.75, 2.2], ['eu50', '50 euro cent', 24.25, 2.38], ['gb10', 'UK 10p', 24.5, 1.85], ['gb2', 'UK 2p', 25.9, 2.03],
]
/** Width and length in mm. */
export const sheets: [string, string, number, number][] = [
  ['letter', 'Letter paper, 8½ × 11 in', 215.9, 279.4], ['a4', 'A4 paper', 210, 297], ['tabloid', 'Tabloid paper, 11 × 17 in', 279.4, 431.8], ['a3', 'A3 paper', 297, 420], ['legal', 'Legal paper, 8½ × 14 in', 215.9, 355.6], ['card', 'Bank card', 53.98, 85.6],
]

/** Focal length as on a 35 mm camera, which phones write into each photo. */
export function lensOf(b: ArrayBuffer): number | null {
  const v = new DataView(b)
  if (v.byteLength < 12 || v.getUint16(0) !== 0xffd8) return null
  try {
    for (let o = 2; o + 4 < v.byteLength;) {
      const mark = v.getUint16(o), len = v.getUint16(o + 2)
      if (mark === 0xffe1 && v.getUint32(o + 4) === 0x45786966) {
        const t = o + 10, le = v.getUint16(t) === 0x4949, u16 = (p: number) => v.getUint16(p, le), u32 = (p: number) => v.getUint32(p, le)
        const find = (dir: number, tag: number) => { for (let i = 0; i < u16(dir); i++) if (u16(dir + 2 + i * 12) === tag) return dir + 2 + i * 12; return 0 }
        const e = find(t + u32(t + 4), 0x8769), f = e && find(t + u32(e + 8), 0xa405)
        return f ? u16(f + 8) || null : null
      }
      if ((mark & 0xff00) !== 0xff00 || mark === 0xffda) return null
      o += 2 + len
    }
  } catch { /* a photo without readable notes */ }
  return null
}

const MOST = 2200
export async function openPhoto(f: Blob & { name?: string }, quarter = 0): Promise<Photo> {
  let bmp: ImageBitmap
  try { bmp = await createImageBitmap(f, { imageOrientation: 'from-image' }) } catch {
    throw new Error(/hei[cf]/i.test(f.type + (f.name ?? '')) ? 'This browser can’t open HEIC photos. On an iPhone, choose Settings, Camera, Formats, Most Compatible, or send the photo as a JPEG.' : 'That file isn’t a photo this browser can open.')
  }
  const k = Math.min(1, MOST / Math.max(bmp.width, bmp.height)), bw = Math.round(bmp.width * k), bh = Math.round(bmp.height * k), side = quarter % 2 === 1, w = side ? bh : bw, h = side ? bw : bh
  const c = document.createElement('canvas'); c.width = w; c.height = h
  const g = c.getContext('2d', { willReadFrequently: true })!
  g.imageSmoothingQuality = 'high'; g.translate(w / 2, h / 2); g.rotate(quarter * Math.PI / 2); g.drawImage(bmp, -bw / 2, -bh / 2, bw, bh); bmp.close()
  const rgba = g.getImageData(0, 0, w, h).data.buffer as ArrayBuffer
  const url = URL.createObjectURL(await new Promise<Blob>((ok, no) => c.toBlob(b => b ? ok(b) : no(new Error('That photo couldn’t be read.')), 'image/jpeg', 0.9)))
  return { url, name: f.name ?? 'Photo', w, h, rgba, f35: lensOf(await f.slice(0, 400_000).arrayBuffer()) }
}

const len = (a: P2, b: P2) => Math.hypot(a[0] - b[0], a[1] - b[1])
/** Whether the sheet looks wider than long in the photo. */
export const lying = (q: Quad) => len(q[0], q[1]) + len(q[2], q[3]) > len(q[1], q[2]) + len(q[3], q[0])
/** How close a four-cornered shape is to a sheet of this size, either way round. 1 is a match. */
export const like = (q: Quad, w: number, l: number) => { const a = (len(q[0], q[1]) + len(q[2], q[3])) / (len(q[1], q[2]) + len(q[3], q[0])), s = Math.max(w, l) / Math.min(w, l), r = Math.max(a, 1 / a); return Math.min(r / s, s / r) }

export const ovalPath = (cx: number, cy: number, a: number, b: number, rot: number, n = 48): P2[] => Array.from({ length: n }, (_, i) => { const t = i / n * 2 * Math.PI, x = a * Math.cos(t), y = b * Math.sin(t); return [cx + x * Math.cos(rot) - y * Math.sin(rot), cy + x * Math.sin(rot) + y * Math.cos(rot)] })
