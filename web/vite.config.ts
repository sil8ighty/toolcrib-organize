import { createHash } from 'node:crypto'
import { readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { defineConfig, type Plugin } from 'vite'

const finish: Plugin = {
  name: 'finish', apply: 'build',
  closeBundle() {
    // The CAD engine is served from /occt so it can be replaced. Drop the
    // second copy the bundler makes, which nothing loads.
    for (const f of readdirSync('dist/assets')) if (f.startsWith('occt-wasm-')) rmSync('dist/assets/' + f)
    const files = readdirSync('dist', { recursive: true, withFileTypes: true }).filter(f => f.isFile() && f.name !== 'sw.js')
      .map(f => `${f.parentPath}/${f.name}`.replaceAll('\\', '/').replace(/^dist\//, '/')).sort()
    const hash = createHash('sha256')
    for (const f of files) hash.update(f).update(readFileSync('dist' + f))
    const sw = readFileSync('dist/sw.js', 'utf8').replace("'organizer-dev', FILES = []", `'organizer-${hash.digest('hex').slice(0, 12)}', FILES = ${JSON.stringify(files.map(f => f === '/index.html' ? '/' : f))}`)
    writeFileSync('dist/sw.js', sw)
  },
}

export default defineConfig({
  plugins: [finish],
  server: { port: 5178, strictPort: true, fs: { allow: ['..'] } },
  preview: { port: 5179, strictPort: true },
  build: { target: 'es2023', assetsInlineLimit: 0, chunkSizeWarningLimit: 1200 },
  worker: { format: 'es' },
  optimizeDeps: { exclude: ['manifold-3d', 'occt-wasm'] },
})
