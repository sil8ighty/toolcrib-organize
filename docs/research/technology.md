# ToolCrib Organizer: technology research (state as of 2026-12-23)

**Tags.** [V] = read directly in a primary source (repo file, registry API, release/commit feed, licence text, benchmark data file, HTTP headers). [S] = secondary: search excerpt, vendor's own benchmark, or a page summarised by a fetch tool from a non-authoritative party. [J] = my judgement. Nothing was installed, built or run; no STEP file was generated or opened. Vendor READMEs are primary for *what the vendor claims*, not proof that it works.

---
## 1. B-rep kernels

### 1.1 Open CASCADE Technology (OCCT)
- Latest is **V8_0_2 (2026-11-26)**; V8_0_1 2026-07-30; commits on 2026-12-23. [V] https://github.com/Open-Cascade-SAS/OCCT/releases.atom , https://github.com/Open-Cascade-SAS/OCCT/commits.atom
- 8.0.0 final dated 2026-05-07, 500+ changes since 7.9.0. [S] https://dev.opencascade.org/content/open-cascade-technology-800-release
- Licence LGPL-2.1 + OCCT exception 1.0. [V] https://github.com/Open-Cascade-SAS/OCCT/blob/master/LICENSE_LGPL_21.txt , https://github.com/Open-Cascade-SAS/OCCT/blob/master/OCCT_LGPL_EXCEPTION.txt
- **STEP is genuine B-rep**: the STEP guide maps `cylindrical_surface`<->`Geom_CylindricalSurface`, `toroidal_surface`<->`Geom_ToroidalSurface`, and `TopoDS_Solid` to `manifold_solid_brep` in AsIs/ManifoldSolidBrep modes. A separate `FacetedBrep` mode exists: **never use it**. AP203/214/242 selectable. [V] https://github.com/Open-Cascade-SAS/OCCT/blob/master/dox/user_guides/step/step.md
- Security: CVEs published 2026-05-01 against 8.0.0rc5 in STL, OBJ, VRML and **IGES/STEP parsers** (CVE-2026-42476..42481). Whether 8.0.2 fixes each was not checked. [V] https://api.osv.dev/v1/query (package `opencascade`, Debian); e.g. https://osv.dev/vulnerability/DEBIAN-CVE-2026-42481

### 1.2 OCCT in WebAssembly / Rust
| Build | Version, date | OCCT | Size (raw / compressed) | Notes |
|---|---|---|---|---|
| **cadrum** (Rust) | 0.9.3, 2026-12-04; first release 2026-03-29 | 8.0.2 prebuilt | its demo app: 12.09 MB / 4.36 MB gzip (HTTP headers) | MIT wrapper. Targets **wasm32-unknown-unknown**, so Rust + OCCT link into one module; needs their wasi-sdk Docker image |
| **occt-wasm** (TS + Rust crate) | npm 5.28.0, crate 8.7.0, both 2026-12-15 | README says 8.0.1 | 21.53 MB / 6.20 MB brotli as served by jsDelivr (README claims ~4.5 MB) | Emscripten, SIMD + tail calls + wasm exceptions; single-threaded; worker helper; XCAF colours; AP203/214/242 |
| **replicad-opencascadejs** | 1.2.1, 2026-11-06 | not checked | 22.94 MB single, 22.48 MB multi | LGPL; replicad itself MIT, 1.2.2 2026-12-09 |
| **opencascade.js** | stable 1.1.1 (2020); beta 2.0.0 (2023-03-23); last commit 2023-03-27 | old | full build 50.31 MB | effectively dormant |
| **opencascade-rs** | 0.3.0, 2026-08-24 | from source/system | n/a | LGPL-2.1; README: "major work in progress"; no WASM claim seen |

Sources [V]: https://crates.io/crates/cadrum , https://github.com/lzpel/cadrum/blob/main/README.md , https://lzpel.github.io/opencascade-wasm32-unknown-unknown-example/ , https://github.com/andymai/occt-wasm/blob/main/README.md , https://cdn.jsdelivr.net/npm/occt-wasm@5.28.0/dist/occt-wasm.wasm , https://data.jsdelivr.com/v1/packages/npm/replicad-opencascadejs@1.2.1?structure=flat , https://registry.npmjs.org/opencascade.js , https://github.com/donalffons/opencascade.js/commits.atom , https://github.com/bschwind/opencascade-rs

- cadrum's demo uses the legacy wasm exception encoding and says it runs on current Chrome/Edge/Firefox; **Safari is not mentioned**. [V] https://github.com/lzpel/opencascade-wasm32-unknown-unknown-example
- cadrum lists shell, offset, fillet, chamfer, boolean, sweep, loft, STEP read/write, colour through STEP/STL/glTF, face/edge history. [V] cadrum README
- cadrum failures: wasm hang on non-BRep input caused by a stubbed `fd_write` (any OCCT stdout write would spin; fixed 2026-11-19) https://github.com/lzpel/cadrum/issues/295 ; `BRepFilletAPI_MakeFillet` crash on two disjoint fillets (#324, closed). [V] https://github.com/lzpel/cadrum/issues?q=is%3Aissue
- occt-wasm minimum browsers verified by its author: Chrome/Edge 114, Safari 17.2, Firefox 121. Known gap: zero-length extrusion lets a wasm exception escape. [V] occt-wasm README
- Threads: opencascade.js docs: single-threaded by default; `-pthread` custom build helps e.g. `BRepMesh_IncrementalMesh`. No boolean speed-up numbers found. [S] https://ocjs.org/docs/advanced/multi-threading/intro
- Bus factor: the last 20 cadrum commits are all by one account; occt-wasm's human commits are essentially one account. [V] https://github.com/lzpel/cadrum/commits.atom , https://github.com/andymai/occt-wasm/commits.atom
- Conflict to note: occt-wasm, brepjs and brepkit share an author, whose brepkit README says it "grew out of building gridfinitylayouttool.com", a product adjacent to ours. [V] https://github.com/andymai/brepkit/blob/main/README.md

### 1.3 Pure-Rust kernels
**2026 is a break with the past**: many new kernels appeared, most under 5 months old. Dates/licences from crates.io [V].

| Kernel | Version / date (first release) | Licence | Booleans | Fillet | Shell | STEP in/out | Evidence of failure |
|---|---|---|---|---|---|---|---|
| **truck** | shapeops 0.4.0, 2024-09-20 (repo active 2026-12-23) | Apache-2.0 | yes, weak | none in the crate list | none seen | yes/yes | Open: booleans **panic on coincident faces/edges** #114; panic+hang fixed only on master #135; STEP silently drops parts #147 |
| **monstertruck** (truck fork) | 0.4.3, 2026-11-23 (2026-03) | Apache-2.0 | yes | yes, rewritten | offset surfaces; solid shell not confirmed | yes/yes | Upstream boolean rewrite reverted: it broke `punched_cube`, `adjacent_cubes_or`. No benchmark runner |
| **fornjot** | 0.49.0, 2024-03-21 | 0BSD | no | no | no | no | README: "**This project has been shut down.**" |
| **CADmium** | none; last commit 2025-09-05 | not checked | - | - | - | - | README: "This repo is inactive" |
| **vcad** | kernel 0.10.0, 2026-09-10 | crates.io MIT, README Apache-2.0 (conflict) | yes | yes | yes | yes/yes | Bench: 51 wrong results, many STEP files not closed, including a plain box cut |
| **brepkit** | 4.12.12, 2026-12-21 | **AGPL-3.0 or commercial** since 3.0.0; <=2.129.x MIT/Apache | yes | yes | yes | yes/yes | README: hard booleans (coincident faces, coaxial, thin) **fall back to a mesh boolean that tessellates curved faces and is not guaranteed watertight** |
| **arris** | 0.15.0, 2026-12-22 (2026-09-05) | MIT/Apache-2.0 | yes | constant radius | yes | yes/yes (AP214 out) | Refuses with typed errors; documented "Not yet" list; single author |
| **cad-kernel** (geomsolver) | 0.42.2, 2026-12-22 (2026-11-01) | MIT/Apache-2.0 | yes | yes per bench (its README lags) | yes | yes/yes (AP214 out; no assemblies in) | None wrong on bench, but its author also wrote the bench |
| **springrep** | 2.6.1, 2026-12-22 (**2026-11-18**) | MIT/Apache-2.0 | yes | yes, variable | yes | yes/yes AP214 | None wrong on bench; five weeks old; WASM use not verified |
| **next.BREP BREP_kernel** | 0.40.0, 2026-12-17 (2026-08-25) | **custom**: modifications must be assigned to Autodrop3d unless you buy a licence | yes | yes | yes | yes/yes | None wrong on bench |
| **ogeom** | 0.27.0, 2026-12-21 (2026-09-18) | LGPL-2.1-only, declared OCCT derivative | yes | yes | yes | yes/yes | not on the bench board |
| **truck-craft** | 0.1.1, 2026-12-23 (2026-12-22) | Apache-2.0 | partial | mostly refused | mostly refused | yes/yes | 616 of 705 cases refused |

Sources [V]: https://github.com/ricosjp/truck/issues/114 , https://github.com/ricosjp/truck/issues , https://github.com/virtualritz/monstertruck/blob/master/README.md , https://github.com/hannobraun/fornjot , https://github.com/CADmium-Co/CADmium , https://github.com/ecto/vcad , https://github.com/andymai/brepkit/blob/main/README.md , https://github.com/andymai/brepkit/blob/main/COMMERCIAL-LICENSE.md , https://github.com/arris-labs/arris , https://crates.io/crates/cad-kernel , https://crates.io/crates/springrep , https://github.com/mmiscool/next.BREP.io_RUST_BREP_KERNEL/blob/HEAD/LICENSE.md , https://github.com/gilbertorconde/ogeom-rs , https://crates.io/crates/truck-craft

- brepkit faceting is not hypothetical: #2374 (2026-11-12) returned 21 planar faces where OCCT kept cylinders, volume 0.36% low. Closed as fixed 2026-11-15, but the current README still documents the fallback. [V] https://github.com/andymai/brepkit/issues/2374 This breaks our hard requirement unless the fallback can be detected and rejected.

### 1.4 Independent-ish benchmark: brep-bench
Kernels write STEP; the harness measures the file's exact solid to 1e-6 and flags faceted/open files. 705 cases. [V] https://github.com/bmander/brep-bench , data https://brepbench.org/board.json (read 2026-12-23)

| Kernel (version on board) | pass+built | refused | wrong | crash/timeout | not implemented |
|---|---|---|---|---|---|
| cad-kernel 0.42.2 | 694 | 0 | 0 | 1 | 10 |
| springrep 2.6.1 | 676 | 17 | 0 | 1 | 11 |
| next.BREP 0.40.0 | 665 | 9 | 0 | 1 | 30 |
| **OCCT 8.0.1 (Python)** | 557 | 82 | **39** | 10 | 17 |
| brepkit 4.6.20 | 152 | 28 | 39 | 0 | 486 |
| arris 0.9.1 | 105 | 45 | 1 | 0 | 554 |
| truck-craft 0.1.1 | 83 | 616 | 5 | 0 | 1 |
| vcad 0.10.0 | 20 | 26 | 51 | 1 | 607 |

OCCT in the categories nearest ours (pass/refused/wrong/crash): boolean 49/0/0/0, tangent 52/0/0/0, parts 12/0/0/0, draft 16/1/0/0, chamfer 43/5/1/0, fillet 44/10/9/1, offset 63/10/2/5, **shell 42/2/12/2**. Its fillet refusals include full-round (radius = half thickness), a round consuming a face, and a block with every edge rounded past a cut.

**Caveats.** The bench author also wrote cad-kernel (top score); kernels tune against public cases; brepkit, arris and vcad rows are older than their current releases; 705 mostly small textbook solids are not field maturity. It shows young kernels are promising and that OCCT is not infallible. It does not show that a five-week-old kernel is safe to ship. [J]

### 1.5 Other engines
- **Zoo/KittyCAD**: the client is MIT, but "The 3D view in Design Studio is just a video stream from our hosted geometry engine"; commands go over WebSockets. No open engine found. Usable only as a hosted API dependency. [V] https://github.com/KittyCAD/modeling-app Proprietary-engine wording [S] https://zoo.dev/blog/zoo-design-studio-v1
- **chili3d** 0.8.0 (2026-10-30): TypeScript app over OCCT 8.0.1 WASM; **AGPL-3.0** (commercial licence available); its C++ WASM module is stated as LGPL-3.0. Reference only. [V] https://github.com/xiangechen/chili3d
- **Concrete** 14.2 (2026-12-23): C++17, MIT, 705/705 on the bench, one developer. WASM build not verified. Watch. [V] https://github.com/Paulllux/concrete
- **occt-rs**: pure-Rust port of OCCT 8.0.2, LGPL-2.1 + exception, version 0.1.0; strong self-reported parity. Watch. [V] https://github.com/Thrivima-Labs/OCCT-Rust

---
## 2. LGPL and OCCT in browser WASM (facts, not legal advice)
Text: https://github.com/Open-Cascade-SAS/OCCT/blob/master/LICENSE_LGPL_21.txt [V]
- **s.5**: linking a "work that uses the Library" with the Library creates an executable that is a derivative of the Library, covered by the licence; s.6 sets the distribution terms.
- **s.6**: you may distribute the combined work under your own terms **if** they permit modification for the customer's own use and reverse engineering for debugging such modifications. You must give prominent notice, supply the licence, and do one of: (a) library source plus your object code so the user can **relink**; (b) a suitable shared-library mechanism; (c) a written offer valid three years; (d) equivalent access from the same place; (e) verify the user already has the materials.
- **OCCT exception** covers only object code incorporating *header-file* material: distributable on your terms with prominent notice. It does **not** mention static linking of the library itself and does not waive s.6. [V] https://github.com/Open-Cascade-SAS/OCCT/blob/master/OCCT_LGPL_EXCEPTION.txt
- **OCCT FAQ**: the old URL now redirects to a page without the FAQ. A search excerpt of the former FAQ says commercial use is allowed with no fees or royalties, notice and a licence copy are required, and you need not disclose application source. [S] https://dev.opencascade.org/resources/faq I found no OCCT statement on static linking or WASM.
- A 2021 OCCT forum reply calls WebAssembly a "gray zone" for LGPL in proprietary apps and mentions a commercial contract; author role unclear. [S] https://occt3d.com/dev/content/can-i-implicitly-link-against-occ-closed-source-visual-studio-application/index.html The current support page sells support and mentions no commercial OCCT licence. [V] https://occt3d.com/technology-support/
- **What others do**: occt-wasm ships the LGPL and exception texts plus `SOURCE.txt` naming tag and OCCT commit, and tells apps serving the `.wasm` to pass the texts on. cadrum's README states "End users must be able to rebuild and relink OCCT". [V] both READMEs
- **Engineering consequence** [J]: ship OCCT + a thin facade as a **separate, URL-replaceable .wasm** with a documented interface; publish facade source and build recipe; keep proprietary Rust in another module; add notices; ensure the ToS does not ban the reverse engineering s.6 protects. cadrum linked straight into the proprietary Rust module is the harder case, because relinking would need our object code. Have counsel confirm.

---
## 3. Mesh
- **Manifold** 4.0.0 (npm 2026-12-09), Apache-2.0. README goal: "guaranteed manifold output without caveats or edge cases"; needs manifold input. WASM 0.60 MB raw, 0.22 MB brotli. Used by OpenSCAD, Blender, Godot. [V] https://github.com/elalish/manifold , https://cdn.jsdelivr.net/npm/manifold-3d@4.0.0/manifold.wasm It yields triangles, so it can **never** feed STEP.
- Rust: `manifold-csg`/`manifold3d` 0.5.1 bindings (2026-12-12, Apache-2.0); native port `manifold-rust` 0.19.10 (2026-12-20, Apache-2.0), which Manifold's README says passes its full test suite. [V] https://crates.io/crates/manifold-csg , https://crates.io/crates/manifold-rust
- `csgrs` 0.20.1 (2025-07-24), MIT, BSP-tree mesh CSG; no manifold guarantee found. [V] https://crates.io/crates/csgrs
- `meshopt` 0.7.0 (2026-10-17), MIT/Apache: optimisation, not booleans. [V] https://crates.io/crates/meshopt
- `truck-meshalgo` 0.4.0 (2024), Apache-2.0; open panics on valid circles/spheres #149 and triangulation #145. [V] https://github.com/ricosjp/truck/issues
- **Use** [J]: Manifold as watertightness gate for STL/3MF and as fast drag preview.

---
## 4. 2D geometry and nesting
| Library | Version | Licence | Arcs kept through offset? |
|---|---|---|---|
| **cavalier_contours** | 0.9.0, 2026-08-20 | MIT/Apache | **Yes**: line+arc polylines, "arcs are not approximated". Round joins only; bulge limited to half circles; booleans on two simple closed polylines |
| Clipper2 (C++) | 3.0.0, 2026-12-02, **now at PolyClipping/Clipper2** (original author retired) | BSL-1.0 | No, polygon library |
| clipper2-rust (pure port) | 2.0.4, 2026-12-17 | BSL-1.0 | No |
| i_overlay | 9.4.0, 2026-12-20 | MIT/Apache | No; polygons, very widely used |
| geo | 0.34.0, 2026-11-30 | MIT/Apache | No arc primitive relied on; geospatial focus |
| kurbo / lyon | 0.13.2 / 1.0.19 | MIT/Apache | Curves / tessellation, not CAD offsetting |
| spade | 2.15.1 | MIT/Apache | Delaunay/CDT |

[V] https://github.com/jbuckmccready/cavalier_contours , https://github.com/PolyClipping/Clipper2 , https://github.com/AngusJohnson/Clipper2 , https://crates.io/crates/clipper2-rust , https://crates.io/crates/i_overlay , https://crates.io/crates/geo , https://crates.io/crates/kurbo , https://crates.io/crates/lyon , https://crates.io/crates/spade ("No" entries for Clipper2, geo and i_overlay are partly my knowledge of their polygon data model.)

**Nesting**: `sparrow` 0.3.0 (2026-10-01), **MIT**, strip packing, has a browser studio; built on `jagua-rs` 2.0.0 (2026-11-07), **MPL-2.0** (file-level copyleft), which covers bins, container holes and continuous rotation. The crates.io crate named `sparrow` is an unrelated database: depend on the git repo. SVGnest MIT, last commit 2019. libnest2d **LGPL-3.0**, last commit 2022. [V] https://github.com/JeroenGar/sparrow , https://github.com/JeroenGar/jagua-rs , https://github.com/Jack000/SVGnest , https://github.com/tamasmeszaros/libnest2d

---
## 5. File formats
- **3MF**: lib3mf 2.5.0 (2026-02-26), BSD-style; WASM npm 2.5.0-fix.2, 2.23 MB. Pure Rust: `threemf2` 0.6.0 (2026-12-16; core 1.3, materials 1.2.1, production; "expect frequent API changes"), `lib3mf` crate 0.1.7 (unrelated MIT port), `threemf` 0.8.1 (0BSD). [V] https://github.com/3MFConsortium/lib3mf , https://www.npmjs.com/package/@3mfconsortium/lib3mf , https://github.com/vshashi01/threemf2 , https://crates.io/crates/lib3mf , https://crates.io/crates/threemf
- **Slicer conventions, from source** [V]:
  - Bambu/Orca: per-part `extruder` in `Metadata/model_settings.config`, project data in `Metadata/project_settings.config`, triangle painting in `paint_color`. https://github.com/bambulab/BambuStudio/blob/master/src/libslic3r/Format/bbs_3mf.cpp , https://github.com/SoftFever/OrcaSlicer/blob/main/src/libslic3r/Format/bbs_3mf.cpp
  - Bambu master now also resolves standard `basematerials`/composites/multiproperties; in Orca I found only `m:colorgroup` + `pid`. Which released Bambu versions include it was not checked.
  - PrusaSlicer 2.9.4: `Metadata/Slic3r_PE_model.config` and `slic3rpe:mmu_segmentation`. https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.4/src/libslic3r/Format/3mf.cpp
  - [J] These are undocumented internals: write standard 3MF plus per-slicer metadata, one object per colour, and regression-test in each slicer.
- **DXF**: `dxf` 0.6.2 (2026-10-03), MIT; `LwPolylineVertex.bulge` allows true arcs. [V] https://docs.rs/dxf/latest/dxf/struct.LwPolylineVertex.html
- **STEP without a kernel**: ruststep 0.4.0 (2024-09-20), its fork step-p21 0.1.1 (2026-08-18), truck-stepio 0.3.0, cadmpeg-codec-step 0.7.13 (2026-12-22, AP203/214/242). Good for *validating* output (entity census), not modelling. [V] crates.io pages of each
- **SVG/STL**: usvg 0.51.0, svg 0.18.0, stl_io 0.11.1. [V] crates.io

---
## 6. Imaging
- **OpenCV** 5.1.0 (2026-11-07). The OpenCV.js build config exposes `findContours`, `ArucoDetector`, `CharucoBoard`, `CharucoDetector`, `calibrateCameraExtended`: photo rectification and scale are covered in-browser. npm `@techstark/opencv-js` 5.0.0-release.1 (Apache-2.0) is 13.3 MB; a custom build should shrink it. [V] https://github.com/opencv/opencv/blob/HEAD/platforms/js/opencv_js.config.py , https://github.com/opencv/opencv/releases.atom
- Markers otherwise: `kornia-apriltag` 0.2.0 (Rust, Apache-2.0), AprilTag C (BSD-2), js-aruco2 (MIT-style). `imageproc` 0.27.0 MIT. [V] https://crates.io/crates/kornia-apriltag , https://github.com/AprilRobotics/apriltag , https://github.com/damianofalcioni/js-aruco2
- **Tracing**: vtracer 1.0.0, MIT/Apache, WASM available; outputs splines, so CAD outlines still need our own line/arc fitting [J]. **Potrace is GPL-2+**; proprietary use needs Potrace Professional. [V] https://github.com/visioncortex/vtracer , https://potrace.sourceforge.net/

| Model | Licence | Browser weights (encoder + decoder) | Verdict |
|---|---|---|---|
| SlimSAM-77 | Apache-2.0 | 8.9 + 4.9 MB quantised | default candidate |
| EdgeTAM | Apache-2.0 | 9.7 + 10.5 MB fp16 | candidate |
| SAM 2.1 tiny | Apache-2.0 (code + checkpoints) | 67 + 10.5 MB fp16; 28.5 + 4.6 q4f16 | quality option |
| MobileSAM | Apache-2.0 | ONNX export supported | candidate |
| BiRefNet | MIT; author says weights are commercially usable though some training sets are non-commercial | lite 114.5 MB, full 490 MB fp16 | server side; counsel to review |
| SAM 3 | custom "SAM License": broad grant, field-of-use bans | 935 MB fp16, 296 MB q4f16 encoder | too heavy for browser |
| RMBG-2.0 | **CC BY-NC 4.0**; paid licence sold | - | avoid. RMBG-3.0 is gated, terms not read |
| EdgeSAM | **S-Lab, non-commercial** | - | avoid |
| U2Net / ISNet | repo Apache-2.0; DIS5K has separate terms; one ISNet ONNX repack is tagged AGPL-3.0 | ISNet 88 MB fp16 | check provenance |

[V] https://huggingface.co/Xenova/slimsam-77-uniform , https://huggingface.co/onnx-community/EdgeTAM-ONNX , https://huggingface.co/onnx-community/sam2.1-hiera-tiny-ONNX , https://github.com/facebookresearch/sam2 , https://github.com/ChaoningZhang/MobileSAM , https://github.com/ZhengPeng7/BiRefNet , https://github.com/facebookresearch/sam3/blob/main/LICENSE , https://huggingface.co/onnx-community/sam3-tracker-ONNX , https://huggingface.co/briaai/RMBG-2.0 , https://github.com/chongzhou96/EdgeSAM/blob/master/LICENSE , https://github.com/xuebinqin/DIS , https://huggingface.co/onnx-community/ISNet-ONNX

- **Runtime**: onnxruntime-web 1.31.1 (2026-10-26), MIT, WebGPU/WebNN/WASM providers, wasm 15-30 MB. Only a subset of operators run on WebGPU. `ort` is still 2.0.0-rc.15 (no stable). [V] https://onnxruntime.ai/docs/tutorials/web/ , https://registry.npmjs.org/onnxruntime-web , https://crates.io/crates/ort No in-browser latency figures were found.

---
## 7. Rendering, UI, platform
- **WebGPU** (gpuweb wiki, last edited 2026-10-02): Chromium shipped on Windows x86/x64, macOS, ChromeOS, most Android, and Linux on Intel Gen12+ (144) and NVIDIA/Wayland (147); Windows ARM64 and other Linux behind a flag. Firefox: Windows (141), Apple Silicon (145/147); Linux and Intel Mac Nightly only; Android off. Safari 26 on macOS/iOS. **A WebGL2 fallback is still mandatory.** [V] https://github.com/gpuweb/gpuweb/wiki/Implementation-Status
- three.js 0.188.0 (2026-12-21), MIT: `WebGPURenderer` falls back to WebGL2 automatically. [V] https://threejs.org/docs/pages/WebGPURenderer.html
- Babylon.js 9.40.0 (Apache-2.0); wgpu 31.0.1 (WebGPU + WebGL2 on web); Bevy 0.20.1 (game engine); three-d 0.19.0; rend3 last released 2022. [V] https://registry.npmjs.org/@babylonjs/core , https://github.com/gfx-rs/wgpu , https://crates.io/crates/bevy , https://crates.io/crates/three-d , https://crates.io/crates/rend3
- **Rust UI**: Leptos 0.8.23 stable (0.9 rc), Dioxus 0.7.10 stable (0.8 alpha), Yew 0.23.0, egui 0.38.1. All pre-1.0. [V] crates.io
- **egui accessibility**: docs say AccessKit is on by default "on native platforms where an adapter is available"; web is not mentioned. AccessKit lists a web adapter, but I could not confirm eframe uses it. Treat egui-on-web as not screen-reader accessible until tested. egui's README also notes immediate-mode layout limits. [V] https://github.com/emilk/egui/blob/main/docs/accessibility.md , https://github.com/AccessKit/accesskit
- **How others split it**:
  - Onshape: Parasolid on geometry servers; the browser gets triangles and draws them with WebGL (2018 article). [V] https://www.onshape.com/en/blog/how-does-onshape-really-work
  - Figma: C++/WASM renderer, WebGPU with dynamic WebGL fallback [V] https://www.figma.com/blog/figma-rendering-powered-by-webgpu/ ; UI around the canvas in TypeScript + React [S] https://madebyevan.com/figma/
  - Zoo: React/Tailwind/XState shell, Rust KCL in WASM, remote engine. [V] https://github.com/KittyCAD/modeling-app
  - All three use DOM UI around a canvas; none uses a canvas-rendered UI. [J]
- **Threads**: `SharedArrayBuffer` needs COOP `same-origin` + COEP `require-corp`/`credentialless`. Safari lacks `credentialless`; Document-Isolation-Policy is Chromium-only (137). Rust threads still need nightly + `build-std` via wasm-bindgen-rayon. [V] https://developer.mozilla.org/en-US/docs/Web/API/Window/crossOriginIsolated , https://github.com/mdn/browser-compat-data/blob/main/http/headers/Cross-Origin-Embedder-Policy.json , https://github.com/mdn/browser-compat-data/blob/main/http/headers/Document-Isolation-Policy.json , https://github.com/RReverser/wasm-bindgen-rayon **Avoid shared-memory threads in the MVP; run several workers, each with its own kernel instance.** [J]
- **Memory**: wasm32 tops out at 4 GB. Memory64 is in Chrome 133, Firefox 134 and now Safari 27.3; caniuse shows 75.9% global. Do not depend on it. [V] https://caniuse.com/wf-wasm-memory64
- **Component model**: `jco` transpiles components to ES modules for browsers. Extra toolchain, no MVP need. [V] https://github.com/bytecodealliance/jco
- **Storage**: OPFS is baseline since March 2023, sync handles in workers only, subject to quota and cleared with site data. Offer explicit file export. [V] https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system
- **CRDT** (all MIT): Yjs 13.6.33 (v14 beta), Automerge 3.6.0 (4.7 MB wasm), Loro 1.21.2 (2.5 MB wasm; Rust core). Not needed for a single-user MVP; keep the document an operation log with stable IDs. [V] https://registry.npmjs.org/yjs , https://registry.npmjs.org/@automerge/automerge , https://registry.npmjs.org/loro-crdt

---
## 8. Server
- axum 0.8.9 (2026-04-14, MIT); tokio 1.55.0. [V] https://crates.io/crates/axum
- **Sandbox**: the `occt-wasm` crate runs the same OCCT WASM under wasmtime with no C++ toolchain, giving memory isolation and client/server parity. wasmtime 52.0.1 (2026-12-22). [V] https://github.com/andymai/occt-wasm/blob/main/README.md , https://crates.io/crates/wasmtime
- [J] Untrusted STEP import (see CVEs) should run in the browser worker or in wasmtime with memory/fuel/time limits. If native OCCT is needed for speed: one process per job, no network, read-only FS, seccomp/gVisor, hard kill. The MVP needs no geometry server.

---
## 9. Scored recommendation [J]
Weights: STEP B-rep fidelity 25, robustness on our operations 25, maturity/continuity 20, licence fit 15, browser + Rust fit 15. Scores 1-5.

| Option | STEP | Robust | Mature | Licence | Fit | /100 |
|---|---|---|---|---|---|---|
| **OCCT 8 WASM** (cadrum or occt-wasm) | 5 | 4 | 5 | 3 | 4 | **86** |
| cad-kernel | 4 | 4 | 1 | 5 | 4 | 71 |
| springrep | 4 | 4 | 1 | 5 | 3 | 68 |
| arris | 4 | 3 | 1 | 5 | 4 | 66 |
| Zoo hosted engine | 4 | 4 | 3 | 2 | 1 | 61 |
| next.BREP | 4 | 4 | 1 | 1 | 4 | 59 |
| truck/monstertruck | 3 | 1 | 2 | 5 | 4 | 55 |
| brepkit | 2 | 3 | 2 | 2 | 4 | 51 |

**Stack**
1. **Rust core** (WASM + native): document model, parametric engine, organizer library, 2D geometry (cavalier_contours; i_overlay or clipper2-rust), DXF/SVG/3MF writers, nesting (sparrow/jagua-rs).
2. **OCCT 8.0.x as a separate WASM module in a worker**, behind our own `Kernel` trait: feature recipe in, B-rep handle/mesh/STEP out. Prototype both cadrum (Rust-native) and occt-wasm (isolated module today), then own the build.
3. **Manifold** for preview and as watertight gate on every STL/3MF.
4. **TypeScript shell (React; Solid or Svelte also viable) + three.js** with WebGL2 fallback. Not egui, not Bevy. Leptos is the credible Rust alternative, at the cost of ecosystem and hiring.
5. **Imaging**: OpenCV.js ChArUco/ArUco rectification, then SlimSAM or EdgeTAM on ONNX Runtime Web, then our own line/arc fitting.
6. OPFS/IndexedDB first; axum service later.
7. **Challengers**: run cad-kernel, springrep and arris nightly on our own corpus; revisit in 6-12 months.

**Top technical risks**
1. OCCT shell/fillet/offset failures on real bins. Mitigate: build cavities and lips from explicit profiles, not `MakeThickSolid`; clamp radii below half-thickness; validate every result.
2. LGPL relink handling in WASM is untested territory: counsel before launch.
3. Silent faceting or an open STEP reaching a customer. Mitigate: CI entity census (no `FACETED_BREP`, expected cylinder/torus counts), re-import, volume compare.
4. Single-maintainer wrappers (cadrum, occt-wasm). Mitigate: fork, pin, reproducible builds.
5. Download and memory: 4-6 MB compressed kernel, plus vision runtime and models on phones. Mitigate: lazy loading.
6. Photo accuracy: marker plane vs tool height (parallax), lens distortion, shiny tools.
7. Slicer colour metadata is undocumented and changes.
8. A fast-moving kernel field may make today's choice look dated: keep the trait narrow.

**Prototype must measure**
- Cold start (download, compile, init) and peak memory for cadrum vs occt-wasm on desktop, iPad/iPhone Safari and mid-range Android.
- p50/p95 regeneration for a 1x1 bin, a 6x4 bin with lip, magnets and dividers, and a foam insert with 30 traced pockets; parameter-drag latency with and without Manifold preview.
- Failure rate over >=10,000 random parameter sets per organizer family: exceptions, hangs, invalid shapes, open shells.
- STEP opened in SolidWorks, Fusion, Onshape, FreeCAD: solid count, analytic faces, volume error, repair warnings.
- STL/3MF accepted by Manifold with no error; colour parts correct in Bambu Studio, OrcaSlicer, PrusaSlicer.
- Arc count and tolerance in DXF after offset, opened in real CAM.
- Photo-to-outline error in mm on known tools across phones.
- Worker recovery after kernel abort or out-of-memory.

Only third-party speed hint: brepkit's own bench times OCCT WASM (occt-wasm 3.8.3, Node) at 30.3 ms for a 16-hole multi-boolean and 6.1 ms for box + fillet. Vendor-run, small parts. [S] https://github.com/andymai/brepkit/blob/main/README.md

---
## 10. Not verified
- Nothing was built or executed: no kernel behaviour, latency, memory or STEP output was tested by me.
- cadrum in Safari; its size with a full feature set (the demo figure is a whole small app); whether its prebuilt OCCT disables modules we need.
- OCCT's position on static linking/WASM and whether a commercial OCCT licence is still sold; the original FAQ page is gone.
- Whether OCCT 8.0.2 fixes the May 2026 CVEs.
- Multi-threaded OCCT WASM gains.
- egui web accessibility; in-browser segmentation latency; RMBG-3.0 terms; commercial prices for brepkit, Potrace Professional and RMBG.
- Star/contributor totals (GitHub API rate limit reached). Maintainer concentration is inferred from the last 20 commits.
- monstertruck solid-shell support; truck fillet work on unreleased branches; springrep and Concrete WASM builds.
- Self-reported claims for occt-rs, Concrete, ogeom, springrep and cad-kernel beyond the public bench data.
