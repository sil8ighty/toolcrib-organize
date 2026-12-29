// Pictures of traced tools. They are too big for the project's own storage, so
// they live in the browser's database and the project keeps only their names.
import { useEffect, useState } from 'react'

const urls = new Map<string, string>(), blobs = new Map<string, Blob>()
let base: Promise<IDBDatabase> | undefined
const db = () => base ??= new Promise((ok, no) => {
  const r = indexedDB.open('toolcrib-organizer', 1)
  r.onupgradeneeded = () => r.result.createObjectStore('pics')
  r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error)
})
const run = async <T>(mode: IDBTransactionMode, go: (s: IDBObjectStore) => IDBRequest<T>) => { const d = await db(); return new Promise<T>((ok, no) => { const r = go(d.transaction('pics', mode).objectStore('pics')); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error) }) }

/** Without storage a picture still lasts until the page closes. */
export async function putPic(id: string, b: Blob) { blobs.set(id, b); try { await run('readwrite', s => s.put(b, id)) } catch { /* private window */ } }
export async function getPic(id: string): Promise<Blob | null> {
  const b = blobs.get(id) ?? await run<Blob | undefined>('readonly', s => s.get(id)).catch(() => undefined)
  if (b) blobs.set(id, b)
  return b ?? null
}

export function usePic(id?: string): string | null {
  const [url, setUrl] = useState(() => (id && urls.get(id)) || null)
  useEffect(() => {
    let on = true
    if (!id) { setUrl(null); return }
    if (urls.has(id)) { setUrl(urls.get(id)!); return }
    void getPic(id).then(b => { if (!b) return; if (!urls.has(id)) urls.set(id, URL.createObjectURL(b)); if (on) setUrl(urls.get(id)!) })
    return () => { on = false }
  }, [id])
  return url
}

/** For project files, which must carry their pictures along. */
export async function packPics(ids: string[]): Promise<Record<string, string>> {
  const out: Record<string, string> = {}
  for (const id of ids) {
    const b = await getPic(id)
    if (b) out[id] = await new Promise(ok => { const r = new FileReader(); r.onload = () => ok(r.result as string); r.readAsDataURL(b) })
  }
  return out
}
export async function unpackPics(all: unknown) {
  if (!all || typeof all !== 'object') return
  for (const [id, url] of Object.entries(all)) if (typeof url === 'string' && /^data:image\/(webp|png|jpeg);base64,/.test(url)) await putPic(id, await (await fetch(url)).blob())
}
