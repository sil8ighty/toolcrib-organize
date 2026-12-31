// Every character a label can use must make a valid solid in both engines.
import { engines } from './engines.ts'
const { core, mesh, solid } = await engines()
const { rack } = core.defaults()
let bad = 0, n = 0
const only = process.argv[2]
for (const { id: font } of core.samples().fonts) for (let c = 33; c < 127; c++) {
  if (only && only !== font) continue
  const ch = String.fromCharCode(c)
  const o = core.build({ kind: 'socket', ...rack, font, label_style: 'inlay', sizes: [{ size: '10', label: ch, pins: { od: { v: 16 } } }] })
  const p = o.parts.find(p => p.role === 'label')
  if (!p) { console.log('nothing drawn for', font, ch); bad++; continue }
  const f = solid.facts(solid.build(p.node)), m = mesh.solid(p.node), off = Math.abs(m.volume() / f.volume - 1)
  n++
  if (!f.valid || off > 0.01 || String(m.status()) !== 'NoError') { bad++; console.log('BAD', font, ch, f.valid, f.volume.toFixed(3), m.volume().toFixed(3)) }
  mesh.clear(); solid.clear()
}
console.log(`${n} characters checked, ${bad} bad`)
process.exit(bad ? 1 : 0)
