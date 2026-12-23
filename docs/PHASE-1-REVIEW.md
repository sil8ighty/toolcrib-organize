# ToolCrib Organizer: Phase 1 review

23 December 2026. Research, concepts, architecture, mockups and roadmap for your review. No application code has been written.

## 1. Recommendation

**Build the storage design tool for machine shops first, and treat Gridfinity as one supported format, not the headline.**

The brief says this should not be another Gridfinity generator. The research makes that a business requirement. Three free browser apps already plan a Gridfinity drawer, split the baseplate to fit a printer and export STEP. Two of them also trace tools from photos, and one of those exports shadow-board DXF. A ToolCrib version of that would compete with free.

I found no product that combines these:

1. Real cutting-tool, collet and toolholder storage, driven by tool size data.
2. Printed organizers, cut foam, plain dividers and bought racks in the same drawer.
3. A foam layout with per-tool depths and spacing checks that exports open DXF and STEP files.
4. One standard layout applied across several toolboxes, with labels and a tool checklist.

That is the opening, and it fits ToolCrib Pro.

**Decisions needed from you are in [section 10](#10-decisions-for-you).**

## 2. Research findings

Full reports with a source for each claim: [Gridfinity](research/gridfinity.md), [foam and tracing](research/foam-and-tracing.md), [tooling dimensions](research/tooling-dimensions.md), [technology](research/technology.md).

### Closest competitors

| Product | What it does well | What it leaves open |
|---|---|---|
| [Gridfinity Layout Tool](https://github.com/andymai/gridfinity-layout-tool) (free) | Drawer plan, 3D, STEP, baseplate splitting, cost list, photo scan with height correction, shadow-board DXF, a wrench set | Centred on Gridfinity. No toolholder storage or shop-wide standards found. **Moving fast, and the one to watch** |
| [Gridmint](https://gridmint.net/en/) (free) | Drawer plan, STEP, photo inserts, 200+ special inserts | Same |
| [DrawerForge](https://github.com/Oliver-Johnson/DrawerForge) (free) | Seven joint types, edge fitting, whole-chest saving | Same, with no foam seen |
| [Tooltrace](https://www.tooltrace.ai/) ($0 or $8 a month) | Photo to foam or Gridfinity, DXF | No drawer planner seen. Foam has no per-tool depth |
| [Hoffmann eForm](https://www.hoffmann-group.com/SE/sv/ravema/services/configuration/design-your-own-custom-inlays/e/45436/) (quote) | 47,000+ tool shapes, stepped milling, labels | You must buy their foam |
| [OSAAP Blue Shadow](https://osaap.com/pages/blueshadow) (free software) | Foam CAD with multi-depth and error checks | Files go only to OSAAP |

### What this changes in the brief

- **STEP export is not unusual any more.** Several free apps claim it. STEP that is reopened and checked before you get it would be better, but it is a quality point and not the pitch.
- **Correcting photos for tool height is not a first.** Small open-source projects do it. I found no commercial product that documents it, so say "accurate for tall tools", never "first".
- **"Most comprehensive" is the wrong first target.** Breadth is where free tools move fastest. Being right about real tools is harder to copy.

### Unmet needs, strongest first

1. **Wasted drawer space.** Averaged over drawers from 250 to 900 mm wide and 250 to 600 mm deep, a 42 mm grid can use 91% of the floor, and 70% in the worst case (my calculation).
2. **Trusting the measurement.** Two published presets for the same IKEA drawer differ by 4 mm, enough to lose a whole column.
3. **Print cost and time.** Users say [it was not worth the time and filament](https://news.ycombinator.com/item?id=44428096). Cut or bought parts should be used where they are cheaper.
4. **Foam rules done by hand.** One vendor's guide has customers [checking spacing in Inkscape](https://www.cisco-eagle.com/uploads/Rousseau-Assembly/Drawer-ToolFoam-TechGuide.pdf).
5. **Tall tools traced too large.** Measured in section 5.

## 3. Existing systems worth learning from

| System | Idea to use | Limit on use |
|---|---|---|
| Gridfinity | 42 mm pitch, 7 mm heights, stacking lip | MIT since April 2023, but an old reference sheet still shows a non-commercial licence. Keep the evidence on file. Trademark not searched |
| GridFlock | Magnet-free latching, edge fitting | MIT, plus CC BY 4.0. Credit required |
| openGrid | Wall and underside mounting | Design CC BY 4.0. Its generator code is non-commercial |
| Neogrid | Print only the joints, use cut boards between | Licence not verified |
| Multiboard | Broad wall system | **Avoid.** Revocable licence with a $50,000 yearly sales cap |
| Aerospace foam control | Two-colour foam, one place per tool | Practice, not a published colour standard |
| Huot toolholder racks | Nylon-lined holder positions | Learn the principle, copy no design |

We write our own generators from published dimensions. No GPL, AGPL or non-commercial code goes into the product.

## 4. Product concepts

1. **Measure the drawer you have.** Take front, middle and back readings. The narrowest one is used. Slides, locks and rivets are blocked out.
2. **The grid is optional.** Use whole cells where they help and exact-fit parts at the edges. In the sample drawer this raises floor use from 90.5% to 94.5%.
3. **One drawer, several ways to make it.** Each item is printed, cut, or bought, and one list covers all of them.
4. **Tools are the starting point.** You add tools. The rack sizes itself from diameter, length and shank, and every dimension records whether it came from a standard, a catalog or your calipers.
5. **Height is checked.** The app adds up base, holder and tool, then warns before a drawer jams.
6. **Photo tracing you can confirm.** Enter thickness, then one caliper reading locks the scale.
7. **Print a fit test once.** Your result sets the clearances for that printer and material.
8. **A shop standard.** One master layout is copied to other toolboxes and adapts to each drawer. It produces addresses, labels and a checklist.

## 5. What I tested

These ran on this PC with OpenCASCADE 7.8.1, the engine already inside ToolCrib CAD. Scripts are in [feasibility](feasibility/).

| Question | Result |
|---|---|
| Can bins be true solids, not meshes? | Yes. Every bin and baseplate reopened from STEP as one valid solid with real planes, cylinders and cones, and meshed with no open edges |
| Is it fast enough? | A 3 × 2 bin with 6 compartments took 0.24 s to build. A 5 × 4 bin with 20 took 0.58 s |
| Can traced outlines go straight into CAD? | They should not. 20 pockets with fitted arcs took 0.04 s and made a 128 KB file. The same pockets at 400 points each took 5.3 s and made a 12 MB file |
| How wrong is a photo of a tall tool? | See below |

**Simulated photo from 620 mm, lengths in mm**

| Tool | Thickness | True | Uncorrected | Corrected |
|---|---|---|---|---|
| Wrench | 8 | 199.5 | 201.7 | 200.4 |
| Screwdriver | 30 | 210.0 | 215.7 | 210.5 |
| Ratchet | 27 | 187.0 | 193.7 | 189.5 |

The ratchet is still 2.5 mm long after correction because its parts sit at different heights. That is why the caliper check is part of the design.

**Not tested:** anything in a browser, on a phone, or with a real camera. These timings are native, and browser timings will be slower. Measuring that is the first job in the roadmap.

One warning from this work: a broken test shape lost its whole upper layer and the CAD engine still called it valid. Export checks must therefore compare volume against a separate calculation.

## 6. Features by release

**R1** first release, **R2** foam and hand tools, **R3** shop scale, **Later** planned for but not scheduled.

| Area | R1 | R2 | R3 or later |
|---|---|---|---|
| Drawers | Size, corner radii, obstructions, several drawers per toolbox, snap, rotate, copy, align, 2D and 3D, collision and height checks, space used, undo, shortcuts, mm and inch | Irregular outlines, suggested layouts | Full optimizer, workshop plans |
| Gridfinity | Baseplates (standard, light, magnet, screw), bins, dividers, scoops, labels, half and custom grids, stacking lip, wall and floor settings, exact-fit edges | Lids, sloped bins, latches, removable dividers | Wall mounting |
| Machine shop | End mills, drills, taps, reamers, ER collets, gauge pins, insert boxes, caliper trays. Flat, stepped and angled. Fraction, decimal, letter, number and metric sizes | CAT, BT and HSK holders, pull studs, lathe tools, boring bars, micrometers, indicators | Setup hardware, load warnings from entered weights |
| Hand tools | General bins and trays | Sockets, wrenches, drivers, hex keys, pliers, hammers, punches | Power tools, gravity battery cradles |
| Bench stands | End mill, drill and collet stands | Tool caddies, sorting trays, soldering | Pegboard and wall panels |
| Foam | None | Photo and phone capture, scale sheet, tracing, point editing, clearance, finger access, pocket depths, layers, labels, spacing checks | Shape library, tool recognition |
| Labels | Text, second colour, tool numbers | Data Matrix and QR, colour coding | Label printer sheets, ToolCrib Pro links |
| Making | Printer profiles, size warnings with the exact dimension, splitting, joints, fit test, plastic volume | Router and laser profiles, kerf, nesting, cut and engrave layers | Orientation advice, print time |
| Export | 3MF, STEP, STL, project file | DXF, SVG, layered foam | STEP, STL and DXF tool import |
| Sharing | Saved on device | Share link | Accounts, sync, community library, teamwork |

About eleven generators cover the full list: bin, baseplate, hole array, taper seat, post rail, slat rack, cradle, traced pocket, box nest, flat panel and wall adapter. Labels, codes, magnets and splits are add-ons that work on all of them. This is how the library can grow without 60 separate tools to maintain.

**Limits I recommend keeping**

- **Batteries:** no rail or latch shapes. No published geometry was found and Milwaukee holds a [patent in this area](https://patents.google.com/patent/US12080906B2/en).
- **Laser cutting foam:** off by default. Sources disagree on fire and fume risk for common foams.
- **Standards wording:** "supports your FOD program", never "compliant".
- **Print time:** shown as a range, because only the slicer knows.

## 7. Mockups

The full set, in dark and light, is on the [design canvas](https://claude.ai/artifact/3WzfRFBwRYUjuYFtJNmAbv). It uses ToolCrib's colours, Manrope, line icons and floating cards. IBM Plex Mono is kept for number fields, as in ToolCrib CAD.

The parts were built at real dimensions in the CAD engine, and fits and lengths on screen come from those models. Names, quantities in the toolbox view and the photo are samples. The **Organizer wordmark is my placeholder**, not approved artwork.

**Layout in 3D.** Library, drawer and properties. The warning is real: the 1/2 in end mills have 2 mm of headroom.
![Layout in 3D](mockups/1-layout-3d.png)

**Layout in plan.** Measured widths, exact dimensions and an offer to fill the open strip.
![Layout in plan](mockups/2-layout-plan.png)

**Bench rack.** Edit tools as a table. No drawer or baseplate needed.
![Bench rack](mockups/3-bench-rack.png)

**Make.** What fits the printer, what does not and by how much, how it splits, and what was checked.
![Make](mockups/4-make.png)

**Trace.** Thickness correction, one caliper check, then the pocket.
![Trace](mockups/5-trace.png)

**Toolbox.** All drawers, what each needs, and the shop standard.
![Toolbox](mockups/6-toolbox.png)

Also included: [phone capture](mockups/5-phone-capture.png) and the light theme for [layout](mockups/1-layout-3d-light.png), [plan](mockups/2-layout-plan-light.png), [rack](mockups/3-bench-rack-light.png) and [make](mockups/4-make-light.png).

### Main workflows

| User | Steps |
|---|---|
| Machinist, new drawer | Measure, paste a tool list, place the suggested racks, fix warnings, export |
| Mechanic, foam insert | Print the sheet, photograph tools, enter thickness, confirm with calipers, arrange, export DXF |
| Maker, one bench stand | Pick a stand, choose sizes, export 3MF |
| Shop lead, standard toolbox | Design a master, copy it to other toolboxes, review what did not fit, print labels and checklists |

## 8. Architecture

Everything runs in the browser for R1. Designs and photos stay on the user's device, and there is no geometry server to pay for.

```
Interface (TypeScript, three.js)
        |  commands and results only
Rust core, compiled to WebAssembly
  document and undo | units | tool data | organizer generators
  2D geometry | fit checks | splitting and nesting | 3MF, DXF, SVG, STL
        |  build recipe
        +--> OpenCASCADE, separate module in a worker --> exact solids, STEP
        +--> Manifold, in a worker --> live preview, closed-mesh check
Imaging worker (OpenCV, on-device tracing model)      loaded when needed
Device storage now. Rust service (axum) for accounts and sync later
```

Each generator writes a recipe, not geometry. OpenCASCADE and Manifold both build it, and their volumes must agree before export.

| Choice | Pick | Reason |
|---|---|---|
| Exact CAD engine | OpenCASCADE 8 | The only mature open option for true solids and STEP. See the note on Rust engines below |
| Interface | TypeScript, not Rust | Onshape, Figma and Zoo all place a web interface around the 3D view. Rust interface kits are all pre-1.0 |
| 3D view | three.js | WebGPU with automatic WebGL fallback. Some browsers still lack WebGPU |
| Outlines | cavalier_contours | Keeps true arcs when offsetting, which gives clean DXF |
| Nesting | sparrow with jagua-rs | Active, permissive licences |
| Tracing | OpenCV with SlimSAM or EdgeTAM | Both models allow commercial use. RMBG-2.0 and EdgeSAM do not |

**A note on Rust engines.** Your brief prefers Rust, so I looked hard here. The young `cad-kernel` beat OpenCASCADE on a [public benchmark](https://github.com/bmander/brep-bench), 694 cases built to 557. Its author also wrote the benchmark, and the project is only weeks old, so I would not ship on it yet. The recipe layer lets us swap engines later without rewriting the generators.

**Design rules from the research**

- Build bin interiors from explicit profiles, not the engine's shell command. The same benchmark recorded 12 wrong results in its shell tests, and none in its cut and join tests.
- Reopen every STEP file and check it for solids, surface types and volume.
- Store nominal size, real size and clearance separately. For example, "HSK63" alone is not enough, because the F63 taper differs from A63.
- Give tool records optional ISO 13399 names, so they can link to ToolCrib Pro.

### Main risks

| Risk | Response |
|---|---|
| OpenCASCADE's LGPL licence requires that users can replace the engine | Ship it as a separate module with build instructions. **Get legal advice before launch** |
| Browser speed or phone memory is too poor | Measured first, before features |
| The ready-made browser builds each depend on one maintainer, and one is the author of the Layout Tool | Use them to prototype, then make our own build |
| Free competitors keep moving | Compete on tool data, mixed materials and shop standards |
| Patent claims on foam software and batteries | Patent review before R2 |

## 9. Roadmap

Each stage ends with a test it must pass.

| Stage | Contents | Moves on when |
|---|---|---|
| 0. Prove it | One bin, one collet block and one 30-pocket insert in the browser. Two OpenCASCADE builds compared. Real phone photos of known tools | Edits feel immediate on a normal laptop, STEP opens cleanly in SolidWorks, Fusion and ToolCrib CAD, and photo error is known |
| 1. Core | Document, undo, units, drawer editor, 2D and 3D, bins and baseplates | A measured drawer is designed, saved and reopened without loss |
| 2. R1, machine shop | Racks, collets, taps, pins, labels, printer fit, splitting, exports | 10,000 random designs per generator with no bad export, and printed parts fit real tools |
| 3. R2, foam and hand tools | Capture, tracing, layers, DXF, nesting, sockets, wrenches, holders | Foam cut from exported files fits the tools it was traced from |
| 4. R3, shop scale | Accounts, sync, standards, checklists, ToolCrib Pro links | One shop runs several toolboxes from one master |

Stage 0 comes first because it can still change the plan cheaply.

## 10. Decisions

Answered by the owner on 23 December 2026:

1. **First audience.** Machine shops and mechanics, together.
2. **Interface language.** TypeScript is fine. It must run in the browser on Mac, Linux and Windows, and may become an installed app later.
3. **Selling model.** Set aside for now. It may be free for ToolCrib customers, so nothing should need a paid server.
4. **Stage 0.** Approved. Later stages are not approved yet.

Also required: every common bin option, reference tools that match real published sizes, sizes the user can change, and scaling between a first and last size, including runs of equal sizes.

Results are in [STAGE-0-RESULTS.md](STAGE-0-RESULTS.md).

Needed from you at some point: approved Organizer artwork, legal review of the LGPL and patent points, and a trademark search before "Gridfinity" appears in marketing.

## 11. What this review does not cover

- Reddit, Printables, MakerWorld and Garage Journal blocked access, so user complaints lean toward technical users.
- Competitor features come from their own pages. I did not test the apps.
- No paid ASME, ISO or DIN standards were bought. Dimensions come from manufacturer tables.
- Impact sockets, wrenches, insert boxes and loaded holder lengths vary too much for presets and must be measured.
