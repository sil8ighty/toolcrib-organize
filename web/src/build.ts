import { useEffect, useRef, useState } from 'react'
import type { Exact } from './engine/exact.worker.ts'
import type { Output, Shown } from './engine/types.ts'
import { exacter, mesher } from './engine/workers.ts'

export type Clash = { row: number; volume: number }

/** Builds the newest design, first as a quick preview and then as exact solids. */
export function useBuild(out: Output | null, paused: boolean) {
  const [preview, setPreview] = useState<{ out: Output; shown: Shown[]; clash: Clash[] } | null>(null)
  const [exact, setExact] = useState<{ out: Output; shown: Exact[]; ms: number } | { out: Output; error: string } | null>(null)
  const [error, setError] = useState('')

  // Live preview: always works on the newest design and skips the ones between.
  const want = useRef<Output | null>(null), busy = useRef(false)
  useEffect(() => {
    want.current = out
    const run = async () => {
      if (busy.current) return
      busy.current = true
      while (want.current) {
        const o = want.current; want.current = null
        try {
          const r = await mesher.call<{ shown: Shown[]; clash: Clash[] }>('build', { parts: o.parts, refs: o.refs }, 20_000)
          setPreview({ out: o, ...r }); setError('')
        } catch (e) { setError((e as Error).message) }
      }
      busy.current = false
    }
    void run()
  }, [out])

  // Exact solids follow once the design settles, again newest only.
  const next = useRef<Output | null>(null), solving = useRef(false)
  useEffect(() => {
    if (!preview || preview.out !== out || paused) return
    const wait = setTimeout(async () => {
      next.current = preview.out
      if (solving.current) return
      solving.current = true
      while (next.current) {
        const o = next.current; next.current = null
        try { setExact({ out: o, ...await exacter.call<{ shown: Exact[]; ms: number }>('build', { parts: o.parts }) }) }
        catch (e) { setExact({ out: o, error: (e as Error).message }) }
      }
      solving.current = false
    }, 350)
    return () => { clearTimeout(wait); next.current = null }
  }, [preview, out, paused]) // eslint-disable-line

  return { preview, exact, error, solids: exact && 'shown' in exact && exact.out === preview?.out ? exact.shown : null }
}
