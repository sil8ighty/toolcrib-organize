# ToolCrib Organizer

Design bins, tool organizers and whole drawers in the browser. Prototype.

## Run it

Needs Node 26 and Rust with the `wasm32-unknown-unknown` target.

```sh
cd web
npm ci --ignore-scripts
npm run core
npm run dev
```

Then open http://localhost:5178. `npm run build` makes the version to host, in `web/dist`.

## Layout

- `core/` Rust: sizes, bin rules, tool data and labels. Turns a design into a list of shapes.
- `web/src/engine/` Two geometry engines read that list. Manifold makes the live view and print meshes. OpenCASCADE makes the exact solids and STEP. Each checks the other.
- `web/src/` The interface.
- `tools/` How the published tool tables became `core/data/tools.json`.
- `docs/` The review, research and results: [Stage 0](docs/STAGE-0-RESULTS.md), then [drawers, any-size bins, labels, edges and leaned wrenches](docs/STAGE-1-RESULTS.md).

## Checks

```sh
cd core && cargo test
sh web/scripts/check-all.sh 0
sh web/scripts/drawers-all.sh 0
node web/scripts/tip.ts
```

The second builds 100 to 200 random designs, and the third lays out 100 to 150 random drawers. Each takes about a minute. Change the number for a different batch. The last one tips every end mill and drill up in its tray and checks that it clears.
