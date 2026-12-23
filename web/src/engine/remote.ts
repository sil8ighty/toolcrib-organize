/** Calls a worker like a function. A stuck worker is replaced. */
export class Remote {
  #make: () => Worker
  #w?: Worker
  #id = 0
  #wait = new Map<number, { ok(v: never): void; no(e: Error): void; timer: number }>()
  constructor(make: () => Worker) { this.#make = make }

  call<T>(type: string, data: object, limit = 60_000): Promise<T> {
    if (!this.#w) {
      this.#w = this.#make()
      this.#w.onmessage = e => {
        const w = this.#wait.get(e.data.id)
        if (!w) return
        this.#wait.delete(e.data.id); clearTimeout(w.timer)
        if (e.data.error !== undefined) w.no(new Error(e.data.error)); else w.ok(e.data.result as never)
      }
      this.#w.onerror = e => this.reset(e.message || 'The geometry engine stopped')
    }
    const id = ++this.#id
    return new Promise<T>((ok, no) => {
      const timer = setTimeout(() => this.reset('The geometry engine took too long and was restarted'), limit) as unknown as number
      this.#wait.set(id, { ok: ok as (v: never) => void, no, timer })
      this.#w!.postMessage({ id, type, ...data })
    })
  }
  reset(why: string) {
    this.#w?.terminate(); this.#w = undefined
    for (const w of this.#wait.values()) { clearTimeout(w.timer); w.no(new Error(why)) }
    this.#wait.clear()
  }
}

/** Worker side: answers calls one at a time. */
export function serve(handlers: Record<string, (data: never) => Promise<{ result: unknown; move?: Transferable[] }>>) {
  let last: Promise<unknown> = Promise.resolve()
  self.onmessage = e => {
    last = last.then(async () => {
      const { id, type } = e.data
      try {
        const { result, move } = await handlers[type](e.data as never)
        self.postMessage({ id, result }, { transfer: move ?? [] })
      } catch (err) {
        self.postMessage({ id, error: String((err as Error)?.message ?? err) })
      }
    })
  }
}
