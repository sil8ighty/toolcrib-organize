# Gridfinity and modular 3D-printed storage: research report

Date of research: 2026-12-23. Not legal advice.

**Evidence tags**
- **[V]** verified: I read the source itself (repo file, LICENSE, API metadata, spec drawing, vendor page, forum thread).
- **[S]** secondary: seen only as a search-result extract, or one party's statement about another party.
- **[C]** my calculation or inference from [V] facts.

Vendor pages prove what the vendor *claims*. I did not operate any of the competitor apps or export files from them.

---

## 0. Findings that should change the plan

1. **The "drawer-first Gridfinity web app" slot is already crowded and mostly free.** At least five products already claim drawer fit + bed splitting + 3D, and three of those also claim STEP (Section 5). A Gridfinity planner alone is not a differentiator.
2. **Gridfinity was relicensed from CC BY-NC-SA to MIT in April 2023, and stale non-commercial notices are still in circulation**, including on the design-reference sheet hosted by the community wiki. Keep evidence of the MIT grant on file.
3. **The leading open-source app and several other tools are AGPL/GPL or CC BY-NC-SA.** Treat them as read-only competitors, not as code sources.
4. **Multiboard should be excluded** from built-in geometry without a written agreement.
5. **A 4 mm measurement difference can change a layout completely.** Two tools ship different IKEA ALEX presets (292 vs 296 mm wide); one gives 6 columns, the other 7. Coverage goes from 83% to 96% [C].

---

## 1. The Gridfinity specification

### 1.1 Status of the "spec"
There is no formal, versioned standard. The community wiki spec page says it is "a work in progress" and mostly embeds one draft drawing. [V] https://gridfinity.xyz/specification/

Sources compared (all [V]):
- **WT8**: "Gridfinity Design Reference v5" by willtree8 — https://gridfinity.xyz/assets/img/spec_draft_willtree8.jpg
- **STU**: Stu142 technical drawings — https://github.com/Stu142/Gridfinity-Documentation (drawing_svg folder)
- **KEN**: kennetek constants — https://github.com/kennetek/gridfinity-rebuilt-openscad/blob/main/src/core/standard.scad
- **OST**: gridfinity_extended constants — https://github.com/ostat/gridfinity_extended_openscad/blob/main/modules/gridfinity_constants.scad
- **CQ**: cq-gridfinity constants — https://github.com/michaelgale/cq-gridfinity/blob/main/cqgridfinity/constants.py

### 1.2 Agreed values

| Feature | Value (mm) | Sources |
|---|---|---|
| Grid pitch | 42 x 42 | all |
| Bin footprint | 41.5 for one unit; n x 42 - 0.5 | WT8, STU, KEN, CQ |
| Height unit | 7; body height = 7 x U | all |
| Height with lip | 7 x U + 4.4 | WT8, STU |
| Bin foot, bottom to top | 0.8 at 45deg, 1.8 vertical, 2.15 at 45deg = 4.75 | WT8, STU, KEN, OST |
| Bin foot to 1U floor | 2.25 bridge (4.75 + 2.25 = 7) | STU, KEN |
| Foot bottom width | 35.6 | WT8; follows from KEN |
| Baseplate socket, bottom to top | 0.7 at 45deg, 1.8 vertical, 2.15 at 45deg = 4.65 | WT8, STU, OST |
| Stacking lip | 0.7 at 45deg, 1.8 vertical, 1.9 at 45deg = 4.4 high, 2.6 deep | WT8, STU, KEN, OST |
| Bin corner radii, outer to inner | 3.75 / 1.6 / 0.8 | STU, WT8 (as diameters 7.5 / 3.2 / 1.6), KEN |
| Baseplate corner radii | 4.0 / 1.85 / 1.15 | STU; WT8 gives 8.0 diameter |
| Magnet | 6 diameter x 2 | gridfinity.xyz, STU |
| Magnet pocket | 6.5 diameter x 2.4 deep | STU, KEN, OST |
| Hole centres | 26 apart; 4.8 from the foot-bottom edge; 8 from the 42 mm cell edge | STU, WT8, KEN |
| Screw | M3; 3.0 hole in the bin | gridfinity.xyz, STU, KEN |

Consistency check [C]: 35.6/2 - 4.8 = 13.0, so centres are 26 apart, and 21 - 13 = 8 from the cell edge. The three ways of quoting the position agree.

### 1.3 Where sources disagree

| Item | Disagreement |
|---|---|
| Baseplate socket height | 4.65 (STU). "~5 mm" (WT8). 4.75 nominal in CQ, which gives an upper chamfer of 2.25, not 2.15 |
| Bin foot in CQ | Upper chamfer computes to 2.40 because 0.25 base clearance is added |
| Base height | OST uses 4.75 + 0.25 = 5.0 as minimum base height |
| Baseplate opening | CQ cuts with 42.2 rather than 42 |
| Lip tip | WT8/STU sharp: 4.4. KEN rounds with 0.6 radius. OST uses 4.4 - 0.6 = 3.8. STU round variant uses R0.5 |
| Magnet pocket | 6.5 x 2.4 loose/glued; KEN also has a 5.86 x 1.9 "Refined" side-insert and 5.9 crush ribs. SliceDock quotes 6.15-6.25 x 2.2-2.4 (https://slicedock.com/gridfinity-generator/) |
| Baseplate screw hole | 3.5 (STU) against 3.0 in bins; 4.2 for heat-set inserts (STU) |
| Hole offset wording | "8" from cell edge (KEN) and "7.75" from bin edge (STU). Same point, different datum |

**Recommendation [C]:** use the 0.8/1.8/2.15 bin, 0.7/1.8/2.15 baseplate and 0.7/1.8/1.9 lip as nominal. Make lip rounding, pocket diameter and clearance explicit parameters, and offer a fit-test print.

---

## 2. Licence and trademark

### 2.1 Gridfinity itself
- Originally **CC BY-NC-SA**. Relicensed to **MIT** in April 2023.
  - Users recorded the announcement from Freedman's video and Discord. [V that the issues say this; S for the video itself] https://github.com/kennetek/gridfinity-rebuilt-openscad/issues/96 , https://github.com/kennetek/gridfinity-rebuilt-openscad/issues/102
  - Wiki issue dated 2023-05-01 says his Thangs items were re-licensed as MIT. [V issue] https://github.com/gridfinity-unofficial/gridfinity-unofficial.github.io/issues/26
  - A Hacker News user cites Freedman's own post as the source. [S: X post not opened] https://news.ycombinator.com/item?id=44420337 -> https://x.com/zackfreedman/status/1650629770156326912
  - The wiki home page now says "released under the MIT license". [V] https://gridfinity.xyz/
  - kennetek's LICENSE reproduces an MIT notice "Copyright (c) 2023 Zachary Freedman and Voidstar Lab LLC". [V] https://github.com/kennetek/gridfinity-rebuilt-openscad/blob/main/LICENSE
- **Conflict still live:** the WT8 reference sheet states "Gridfinity is licensed CC BY-NC-SA and your projects should be licensed accordingly". [V] https://gridfinity.xyz/assets/img/spec_draft_willtree8.jpg
- Alexandre Chappel's Assortment System, which partly inspired Gridfinity, is listed as **CC BY-NC-SA**. [V on the wiki; Chappel's own terms not checked] https://gridfinity.xyz/
- I could not open Freedman's Thangs page (HTTP 403), so the primary MIT statement is **not first-hand verified**.

### 2.2 Trademark
- I found no Gridfinity trademark record, but only through general web search. I did **not** query USPTO, EUIPO or UKIPO. **Status unknown; do not read this as "no trademark".**
- Competitors use "Gridfinity-compatible" plus a non-affiliation line, e.g. https://gridmint.net/en/ and https://gridfinitytool.com [V].

### 2.3 Practical rules [C]
- Reproduce the MIT notice for Gridfinity in the product.
- Dimensions are functional facts, but do not copy the WT8 or STU drawings: STU's repo is CC BY-NC-SA [V] https://github.com/Stu142/Gridfinity-Documentation/blob/main/LICENSE
- Do not put "Gridfinity" in the product name before a trademark search.

### 2.4 Project-by-project

GitHub dates and stars from the GitHub API on 2026-12-23.

| Project | Innovation | Licence | Maintained? | Tag |
|---|---|---|---|---|
| kennetek/gridfinity-rebuilt-openscad | De facto geometry reference; compartments, tabs, vase mode, divided bases | MIT | Last push 2025-08-31, 2,338 stars, 111 open issues/PRs. A user asked if it is maintained: /issues/199 | V |
| ostat/gridfinity_extended_openscad | Widest OpenSCAD set: item holders, lids, drawers, sockets, trays | **GPL-3.0** | Yes, 2026-09-25 | V |
| vector76/gridfinity_openscad | Early OpenSCAD base for ostat | MIT | No push since 2024-02-16 | V |
| michaelgale/cq-gridfinity | CadQuery; true STEP output; lite style, rugged box, drawer spacers | MIT | Last push 2025-04-08 | V |
| Le0Michine/FusionGridfinityGenerator | Fusion add-in | **CC BY-NC-SA 4.0** (badge on repo page) | Yes, 2026-12-09 | V |
| Stu142/FreeCAD-Gridfinity-Workbench | FreeCAD parametric bins and plates | LGPL-2.1 | 2026-03-04 | V |
| jeroen94704/gridfinitycreator | Web STL/STEP generator (gridfinity.bouwens.co) | **CC BY-NC-SA 4.0** | Repo 2026-12-10; the wiki commented out its link on 2026-11-30 because of TLS errors | V |
| gridfinity.perplexinglabs.com | Popular hosted front end; includes GridFlock | **Not found** | Site is up | Licence unverified |
| gridfinitygenerator.com | Web box, baseplate, STL cutout, collections; STL export | Proprietary (Flinck Technologies AB) | Yes, changelog entry 2026-12-18 | V |
| andymai/gridfinity-layout-tool | Full planner; OpenCascade in WASM | **AGPL-3.0**; no outside PRs | Very active, v4.596.0 on 2026-12-23 | V |
| yawkat/GridFlock | Bed splitting, puzzle joints, half/fractional/dynamic edge cells, click latches, openGrid adapter | MIT + CC BY 4.0; some openGrid models CC BY 4.0 | Yes, 2026-12-11 | V |
| ClickGroove (part of GridFlock) | Notch in the bin lets the plate hold it without constant stress, reducing creep | As GridFlock | Yes | V |
| GRIPS (MakerWorld) | Interlocking baseplates | Standard Digital File License (no reuse) | Not checked | S |
| GridPlates | Interlocking baseplates | GridFlock's README says it was "DMCA'd"; no notice found | Unknown | S |
| Clickfinity / ClickPlates (jrymk) | Magnet-free latch plate | **CC BY-NC-SA 4.0** shown on repo page | Author discontinued the bins | V |
| Clickfinity Refined | Latch + Refined | "more restrictive of the two" parent licences | Not checked | S |
| Gridfinity Refined (grizzie17) | Side-insert magnets, centre thumbscrew | **Could not verify** | Not checked | - |
| Pred's bins / labels | Swappable printed labels; storage cases | **Could not verify** | Not checked | - |
| Lite / Ultra Light bins | Thin floor; less plastic | Per-model on Printables; unverified. cq-gridfinity has an MIT "lite" implementation | Catalog lists updates to 2026-08-09 | V catalog |
| Half-grid (21 mm) | 0.5-unit bins and plates halve the worst-case gap | A dimension idea; implementations vary. GridFlock's is MIT | Yes | V |
| Vertical / wall | Vertical baseplate, wall racks (catalog); Bingrove wall plate with hooks + latch | Per-model; Bingrove Apache-2.0 | Bingrove 2026-12-02 | V |
| gridfinity-rebase | Swaps the base on existing STLs | GPL-3.0 | 2025-01-13 | V |

Sources: https://github.com/<owner>/<repo> for each; catalog https://github.com/jeffbarr/gridfinity-catalog ; GridFlock licence https://github.com/yawkat/GridFlock/blob/main/LICENSE ; Bingrove https://github.com/DonDavis-vibe/Bingrove ; GRIPS https://makerworld.com/en/models/704997

**Code-reuse summary [C]:** safe with attribution: kennetek, vector76, cq-gridfinity (MIT), GridFlock (MIT). LGPL needs care. GPL/AGPL (ostat, layout tool, rebase, Pocketry, DrawerForge) would impose copyleft on a derived product. CC BY-NC-SA (Fusion add-in, gridfinitycreator, ClickPlates, STU docs, QuackWorks) is unusable commercially.

---

## 3. Adjacent modular systems

| System | What it is | Commercial position | Tag |
|---|---|---|---|
| **Multiboard / MultiBuild** | Pegboard-like wall system, 25 mm holes | See 3.1. **Avoid.** | V |
| **openGrid** (DavidD) | 28 mm wall/desk grid; claims Gridfinity, Multiboard, HSW, GOEWS compatibility | Docs README: CC BY 4.0. Commercial use allowed with attribution | V https://github.com/openGrid-3D/openGrid-docs |
| **openGrid tile generator** (MakerWorld) | Customizer | Tiles CC BY; the *code* CC BY-NC-SA | S https://makerworld.com/en/models/1304337 |
| **QuackWorks** (Andy Levesque) | OpenSCAD library for mounts and Underware-type parts | **CC BY-NC-SA 4.0** | V https://github.com/AndyLevesque/QuackWorks |
| **Underware** (Hands on Katie) | Snap cable channels; now recommends openGrid, calls Multiboard "legacy" | Site says "Free / Open Source" but shows no licence name | V page, licence unverified https://www.handsonkatie.com/underware |
| **Neogrid** (Hands on Katie) | Printed junctions + cut boards (uPVC/MDF/acrylic, 8.5 mm default); works on openGrid or Gridfinity | "Free STL and source"; no licence name | V page, licence unverified https://www.handsonkatie.com/neogrid |
| **HSW** (RostaP) | Hexagonal wall panels | **Original licence unverified** (Printables blocked). Derivatives differ: MIT generator, CC BY 4.0 repo | V derivatives https://github.com/sgenoud/replicad-hsw-generator , https://github.com/gbrunow/hsw |
| **SKADIS** | IKEA steel/wood pegboard | IKEA product and brand; describe compatibility only. Slot pitch **not verified**: measure a board | V product exists https://www.ikea.com/us/en/p/skadis-pegboard-white-00320803/ |
| **French cleat** | Generic woodworking method | No licence identified as needed | C |
| **IKEA ALEX etc.** | Most common preset target | Dimensions vary by source and batch; see 4.1 | V |
| **Raaco / Sortimo / T-Boxx / L-Boxx** | Commercial assortment boxes | Gridmint ships Systainer, L-BOXX and MAKPAC templates. No official insert dimensions or licences found | V https://gridmint.net/en/ |
| **MakerWorld customizers** | Hosted OpenSCAD generators | Mixed licences; see 3.2 | S |

Neogrid is the most interesting idea here: print only the joints and cut the long dividers from sheet stock. It answers the cost and time complaints and suits a tool that can also output cut lists.

### 3.1 Multiboard in detail [V]
Legal code updated 19 Dec 2025: https://docs.google.com/document/d/1C0-Iyxydqk_d2I3o_5ualJ9Ywt9gwVdl9eukvC8JeKA/ ; summary https://multibuild.io/license
- Default grant is personal use only, and revocable.
- Selling printed parts needs the "Multi Partner" subscription, capped at **USD 50,000** gross per rolling 12 months.
- "Designed Works" means *any physical product produced or derived from a Design*.
- Remixes must be a "substantial change" and carry the same conditions; you grant Multiboard an irrevocable licence and indemnify it.
- **No injection moulding.**
- **No collection or index of more than 100 links, files or references** to Designs. This bears directly on a parts library.
- Community Promise: functional parts must become free for *personal use* within 6 months; an uncured breach releases the project as CC0. It does not grant commercial rights now. https://multibuild.io/community-promise
- Users object strongly: https://news.ycombinator.com/item?id=44421022 , https://news.ycombinator.com/item?id=44421719

### 3.2 MakerWorld Standard Digital File License
Quoted by a forum user, not read on MakerWorld: it bars sharing, selling, hosting and derivative works of the digital or printed object. [S] https://forum.bambulab.com/t/understanding-makerworlds-standard-digital-file-license/257609
Creators can sell commercial licences through a paid membership. [V] https://blog.bambulab.com/empowering-our-creators-with-new-commercial-license-membership/
Implication [C]: do not import or bundle MakerWorld models. Let users bring their own files.

---

## 4. What users complain about

**Coverage limit:** Reddit refuses our tools, so **there is no direct r/gridfinity evidence here**. Printables, MakerWorld and Garage Journal also returned 403. The evidence is GitHub issues, Hacker News, the Bambu forum and maker write-ups. These lean technical, so treat frequency as unknown.

### 4.1 The 42 mm grid wastes space in real drawers (strongest)
- "you are always going to be left with gaps on the side... up to 40mm". [V] https://news.ycombinator.com/item?id=44420130
- The usual fix is half cells, cutting the worst case to about 20 mm. [V] https://news.ycombinator.com/item?id=44420387
- Bingrove: a 250 x 305 mm drawer goes from 83% to 97% usable when edge bins extend into the margin. [V, vendor figure] https://github.com/DonDavis-vibe/Bingrove
- Bambu forum: "tempting but it's not exactly space efficient". [V] https://forum.bambulab.com/t/public-chat-talk-to-anyone-about-anything/67442

Grid coverage from published presets [C]:

| Drawer (mm) | Cells | Coverage |
|---|---|---|
| ALEX 292 x 522 (SliceDock) | 6 x 12 | 83.3% |
| ALEX 296 x 522 (GridfinityTool) | 7 x 12 | 95.9% |
| MALM 720 x 430 | 17 x 10 | 96.9% |
| MICKE 312 x 390 | 7 x 9 | 91.3% |
| US toolbox 558.8 x 406.4 | 13 x 9 | 90.9% |
| Husky 660.4 x 457.2 | 15 x 10 | 87.6% |

Dimensions: https://slicedock.com/gridfinity-generator/ and https://gridfinitytool.com [V]. Seven columns need 294 mm, so the two ALEX presets land on opposite sides of the threshold.

### 4.2 Print time, filament and magnet cost
- "it wasn't worth the time, effort and filament + electricity costs". [V] https://news.ycombinator.com/item?id=44428096
- Filling several drawers can mean "weeks printing everything". [V] https://news.ycombinator.com/item?id=44421906
- A 3x4 bin is about $2 of plastic, against at most $1 for a similar IKEA bin. [V] https://bricknerd.com/home/a-3d-printed-approach-to-smarter-lego-storage-11-25-25
- Vendor estimates: 350-500 g of baseplate for a 4x10 drawer (https://www.snapmaker.com/blog/3d-printed-organizers/); 0.8-1.5 kg to fill a 72-cell ALEX drawer, with 576 magnets for plate and bins (https://slicedock.com/gridfinity-generator/). [V as vendor claims]
- ClickPlates' author says dropping magnets cut cost "by at least half". [V] https://github.com/jrymk/gridfinity-eco
- Counterpoint: some users say time does not matter because the printer is idle. https://news.ycombinator.com/item?id=44420108

### 4.3 Baseplates larger than the bed
- Request open since May 2023: manual splitting wastes space. [V] https://github.com/kennetek/gridfinity-rebuilt-openscad/issues/115
- A user would rather buy a moulded plate than "fiddling with glue and interlocking puzzle pieces". [V] https://news.ycombinator.com/item?id=44425266
- Splitting is still error-prone in dedicated tools: padding ignored (https://github.com/andymai/gridfinity-layout-tool/issues/1498), needless splits (/issues/1359), pieces that exceed the bed (https://github.com/yawkat/GridFlock/issues/22). [V; all closed]

### 4.4 Whole-layout workflow
- "Have to individually export bins and base plates." [V, closed] https://github.com/andymai/gridfinity-layout-tool/issues/2395
- L-shaped bins in both layout and bin design. [V, closed] /issues/1338

### 4.5 Geometry quality
- "none of them are manifold. I have to fix them in bambu studio". [V, closed] https://github.com/andymai/gridfinity-layout-tool/issues/1490
- Exports stayed at 42 mm after the user set another pitch. [V, closed] /issues/1184
- Lid and base mismatch at non-42 mm pitch. [V, closed] https://github.com/ostat/gridfinity_extended_openscad/issues/134

### 4.6 Magnets, latches and fit
- Request to avoid gluing magnets; open since January 2023. [V] https://github.com/kennetek/gridfinity-rebuilt-openscad/issues/56
- Magnet stress and removal groove. [V] https://github.com/ostat/gridfinity_extended_openscad/issues/31
- Latches loosen over time: GridFlock documents creep in click designs. [V] https://github.com/yawkat/GridFlock
- Photo-traced pockets need a tolerance control. [V, closed] https://github.com/tracefinity/tracefinity/issues/105 ; finger pockets where the user is working [V, open] /issues/167

### 4.7 The system itself
gridfinity-eco's author lists: 42 mm is too small for fingers unless bins are shallow; stacking lips thicken walls or obstruct removal; multi-unit bases cost depth; stacking is rarely used. [V] https://github.com/jrymk/gridfinity-eco

### 4.8 STEP
Weaker evidence than expected. I found general requests for STEP over STL [S] https://forum.bambulab.com/t/cad-files-only/261362 but no Gridfinity thread I could read. Several apps now offer STEP, so STEP alone is **not** a gap.

---

## 5. Full-suite layout web apps, 2025-2026

"-" means the pages I read do not mention it; it may still exist.

| App | Drawer fit | 3D | STEP | Bed split | Parts list / cost | Photo trace | Foam / DXF | Price |
|---|---|---|---|---|---|---|---|---|
| **Gridfinity Layout Tool** | Yes; perimeter import from SVG/DXF; half-grid | Yes | Yes | Yes | Print list with filament, time, cost | Yes | Shadow board SVG/DXF; "foam" absent from its changelog | Free; AGPL; self-host |
| **Gridmint** | Yes; furniture and case templates; height check | Yes | Yes | Yes, puzzle joints | Parts + shopping list, time, cost | Yes | Outline SVG/DXF | Free, donations and partners |
| **DrawerForge** | Yes; half cells, fitted edge cells; saves several drawers per chest | Yes | Yes | Yes; 4 split modes, 7 joint options | Print plan, material, optional cost | - | - | Free; AGPL |
| **GridfinityStudio.com** | Yes | Yes | - (STL) | GridFlock-powered plates | Print queue | Paid credits | - | Free; $29 / $79 one-time (founder); commercial use in the $79 tier |
| **GridfinityTool.com** | Yes, 10 presets | Yes | - | Yes, dovetail | Filament, time, magnet count | - | - | Free |
| **SliceDock** | Yes, 5 presets | Yes | - | Yes, evenly | Magnet count | - | - | Free |
| **MakeGridfinity** | Yes, height check | Not stated | - | Yes | Parts list, filament | Yes | - | Free single files; $9.99 pack |
| **Gridpitch** | Fits any pitch to the drawer; re-bases 42 mm bins | Yes | - (STL) | Yes | - | "Coming soon" | - | Free; Pro CAD 48/yr |
| **Binforge** | Layout + auto-fill gaps | Live preview | - (STL/3MF) | Yes | Filament, time | Yes | - | Free |
| **gridfinitygenerator.com** | Collections with bounds + autofill | Yes | - (STL) | Build plate shown; clips | - | Imports STL for cutouts | - | Free; paid tiers raise save limits |
| **Tooltrace** | No layout seen; insert-focused | - | - | - | Can order foam | Yes | **Yes: foam, DXF, SVG; 5S pitch** | Free; Pro $8/mo |
| **GridPilot** | Single tray | Preview | - | - | - | Yes | DXF for laser | 100 sq in/mo free; $3.99; $16.99 |

Sources [V]: https://github.com/andymai/gridfinity-layout-tool ; https://gridmint.net/en/ ; https://github.com/Oliver-Johnson/DrawerForge ; https://gridfinitystudio.com ; https://gridfinitytool.com ; https://slicedock.com/gridfinity-generator/ ; https://makegridfinity.cc/ ; https://gridpitch.io/ ; https://binforge.app/ ; https://gridfinitygenerator.com/en/changelog ; https://www.tooltrace.ai/ ; https://gridpilot.us/

Others exist: the catalog's online-generator list has 60+ entries, many added in 2026. https://github.com/jeffbarr/gridfinity-catalog

**What I did not see in any one product [C]:**
- Foam *and* Gridfinity *and* cut-sheet dividers mixed in the same drawer.
- A toolbox or shop model that spans drawers, with a consolidated BOM. DrawerForge saves several drawers, but its pages do not mention a combined BOM.
- 5S documentation, revisions, or repeating one standard drawer across workstations. Tooltrace markets to 5S but shows no layout suite.
- Obstructions such as slides, screw heads or handles as first-class objects. The Layout Tool's perimeter import is the closest.
- Guided measuring with tolerance, i.e. a warning that a drawer is 2 mm short of another column.

**Security note:** GitHub search shows clone repos of the Layout Tool and a Copilot extension that link to a raw-IP sslip.io host (e.g. rhythmanbusnips/dpudfc). They look like impostor copies. I did not visit them. Do not clone or link them.

---

## 6. Strongest unmet needs, ranked [C]

1. **Use the whole drawer, not the nearest multiple of 42.** Fitted edge bins, half cells, or non-grid zones, chosen automatically. Partly served by DrawerForge and Bingrove.
2. **Measurement confidence.** Threshold warnings, several-point measuring, preset provenance.
3. **Mixed media in one drawer**: printed bins + foam + cut dividers.
4. **Cost and time before committing**, with cheaper alternatives suggested (lite bins, no magnets, sheet dividers).
5. **Whole toolbox / shop scope**: many drawers, one BOM, one print plan, repeatable standards.
6. **Dependable bed splitting and geometry**: bed fit including padding and joints; guaranteed closed solids.
7. **Magnet-free retention that lasts**, with a fit-test coupon.
8. **Fit control for tool pockets**: offset, finger access, per-tool depth.
9. **Clean licensing**: explicit commercial rights on output, and provenance for every library part.

---

## 7. Not verified

- Reddit: no access. The r/gridfinity part of the brief is unmet.
- Printables, MakerWorld, Thangs, Garage Journal: 403. So licences for Pred's bins, Gridfinity Refined, HSW original, and lite/half-grid models are unknown, and GRIPS is from a search extract.
- Freedman's own MIT statement (video, X, Thangs): only via third parties and the reproduced notice.
- Gridfinity trademark: no registry searched.
- GridPlates DMCA: only GridFlock's README. Claimant and grounds unknown.
- Underware and Neogrid licence names; perplexinglabs licence and features (page is script-rendered).
- SKADIS slot pitch; Raaco/Sortimo insert dimensions.
- gridfinitylayouttool.com returned 429; its features come from the GitHub README and changelog.
- gridfinitygenerator.com paid prices did not appear in the page text.
- No app was operated; no export was tested for STEP quality or watertightness.
