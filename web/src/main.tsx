import { createRoot } from 'react-dom/client'
import { App } from './App.tsx'
import { Core } from './engine/core.ts'
import coreUrl from './assets/core.wasm?url'
import './style.css'

const root = createRoot(document.getElementById('root')!)
try {
  const core = await Core.load(await (await fetch(coreUrl)).arrayBuffer())
  root.render(<App core={core} />)
} catch (e) {
  root.render(<p className="fatal">ToolCrib Organizer couldn’t start. This browser may be too old. Update it and reload. <small>{String(e)}</small></p>)
}

// Keeps a full copy of the app on this computer, so it opens without internet.
if (import.meta.env.PROD && 'serviceWorker' in navigator) void navigator.serviceWorker.register('/sw.js')
