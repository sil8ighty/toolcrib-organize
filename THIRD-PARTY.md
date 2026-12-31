# Third-party parts

| Part | Used for | Licence |
|---|---|---|
| OpenCASCADE, through occt-wasm | Exact solids and STEP | LGPL 2.1 with exception. Wrapper is MIT or Apache 2.0 |
| Manifold | Live view and print meshes | Apache 2.0 |
| three.js, React, fflate | 3D view, interface, zip files | MIT |
| serde, serde_json, ttf-parser | Data and fonts in the Rust core | MIT or Apache 2.0 |
| cavalier_contours, static_aabb2d_index | Offsets and joins of foam outlines | MIT or Apache 2.0 |
| Manrope, IBM Plex Sans, IBM Plex Mono | Text and labels | SIL Open Font License 1.1 |
| Roboto, Roboto Condensed, Roboto Slab, Roboto Mono, Open Sans Condensed (all Bold) | Lettering to choose from, in `core/assets/` | Apache 2.0, text in `core/assets/Apache-2.0.txt` |

OpenCASCADE is kept as separate files in `web/public/occt`, with its licence texts, so anyone can replace it with their own build. Have a lawyer confirm this before release.

Tool dimensions are facts read from makers' published tables. `core/data/tools.json` lists each source. Maker names belong to their owners.
