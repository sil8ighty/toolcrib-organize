import { copyFileSync, mkdirSync } from 'node:fs'
const at = p => new URL(p, import.meta.url)
mkdirSync(at('../src/assets/'), { recursive: true })
copyFileSync(at('../../core/target/wasm32-unknown-unknown/release/organizer_core.wasm'), at('../src/assets/core.wasm'))
// OpenCASCADE stays a separate file that anyone can swap for their own build,
// as its LGPL licence requires. Its licence texts travel with it.
const from = '../node_modules/occt-wasm/', to = '../public/occt/'
mkdirSync(at(to), { recursive: true })
for (const f of ['dist/occt-wasm.js', 'dist/occt-wasm.wasm', 'LICENSE_LGPL_21.txt', 'OCCT_LGPL_EXCEPTION.txt', 'LICENSE_RAPIDJSON.txt', 'LICENSE-MIT', 'LICENSE-APACHE', 'SOURCE.txt'])
  copyFileSync(at(from + f), at(to + f.replace('dist/', '')))
