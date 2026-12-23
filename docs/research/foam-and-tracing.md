# Foam inserts, shadow boards, 5S and photo-to-outline: research report

Research date: 2026-12-23. No code written.

## How to read the evidence labels

- **[V]** verified-from-source: the cited page, repo file, issue or PDF was opened. Web pages were read through a fetch tool that extracts text with a small model, so treat exact wording as reliable-but-recheck before quoting publicly. GitHub issue/PR text and the Rousseau, Lista, Snap-on, UW and FAA PDFs were read directly as text.
- **[S]** secondary: seen only in a search result summary/snippet, a reseller listing, or a third party describing the product.
- **[I]** my inference or arithmetic.
- "Not stated" means the page I read does not say; it does not mean the feature is absent.

---

## 1. Design tools and services

### 1.1 Industrial incumbents (closest to the full ToolCrib concept)

**OSAAP Blue Shadow (OSAAP America)**. The most complete foam-specific CAD found.
- Free CAD software, current version 5; download is by request/approval. [V] https://osaap.com/pages/blueshadow ; "pending approval" [V] same page
- Imports .jpeg photos taken on OSAAP's own light panel; the panel frame is the known datum for scale. [V] https://osaap.com/pages/blueshadow
- Tool database searchable by part number; a list of part numbers can be pasted into the "tool commander". [V] https://osaap.com/pages/tool-database
- Two-click finger slots, align/straighten, text, red error highlighting in a final check, per-tool depth display including multi-depth, warning if a tool still has the default 15 mm depth. [V] https://osaap.com/pages/blueshadow
- Saves to proprietary .bord / .tool files sent to OSAAP for manufacture; no open export (DXF/SVG/STEP) is described. [V] https://osaap.com/pages/blueshadow
- Blue Mobile: phone capture over a purchased light panel, approvals, project tracking. [V] https://osaap.com/software/blue-mobile/
- Default milling tolerance "5% of the overall cutout". [V] https://support.osaap.com/knowledge/what-is-the-tolerance-of-the-milling-process-used-to-make-the-cut-outs-in-the-foam
- **IP flag:** OSAAP says its drag-and-drop feature (a .tool file embedded behind a tool image) is patented. [V] https://osaap.com/pages/tool-database . I found no patent number. Needs a freedom-to-operate check by counsel.
- Prices of light panel and foam: not found.

**Hoffmann Group eForm**. The strongest browser-based competitor.
- Browser drag-and-drop editor, with/without-tool view; over 47,000 Hoffmann tool shapes plus 3,000 Stahlwille contours; designs saved for reorder. [V] https://www.hoffmann-group.com/SE/sv/ravema/services/configuration/design-your-own-custom-inlays/e/45436/
- Phone/camera 2D scan on free printed templates; optional professional 3D scan (send-in, scan tour or on-site). [V] same
- Grip recesses, laser labelling, stepped 3D milling; 3D foam in 30/45/60/90 mm; six signal colours under an anthracite top layer; ESD and fire-retardant variants. [V] same
- Rules: at least 5 mm floor; 1 mm safety allowance; editor usable height is 5 mm less than the drawer; grip recess 25 mm wide; 12 to over 20 mm web between self-designed pockets, growing with depth. [V] https://hoffmann-group.com/IN/en/hin/services/configuration/foam-inlays/faq/e/48832
- Tall items: draw the outline on paper, cut it out, and scan the cutout. [V] same FAQ
- Needs an eShop account; quote-based; exports not mentioned. [V] configurator page above

**Snap-on TRUE-FIT / Level 5 Tool Control**
- CAD layout from a tool list, "over 30,000 multi-view tool and product silhouettes", multi-level error checking, direct export to the foam cutting machine. Brochure dated 1/2006. [V] https://www1.snapon.com/V2/Groups/cmsINDUKau/ToolBags/L5_True_Fit.pdf
- Driven through the Snap-on account manager; can be used on the customer's site. [V] https://www1.snapon.com/Files/StationaryStorageSys/V5True-FitSheet.pdf
- Current page: in-house foam manufacturing, CAD designers, in-house laser engraving of tools with kit or serial IDs, networked/automated tool control. [V] https://www.snapon.com/Aviation/Aviation-Solutions/Tool-Kitting/Custom-Tool-Kits.htm
- Whether TRUE-FIT still exists under that name in 2026: not verified. No public price.

**Rousseau Metal Customized Foam for Tools (R58)**
- Service: customer photographs tools on cardboard cut to foam size; Rousseau draws and cuts, or the customer draws in Inkscape/Illustrator and submits a PDF. Charged by number of tools plus a flat drawing fee; amounts not given. [V] https://www.cisco-eagle.com/uploads/Rousseau-Assembly/Drawer-ToolFoam-TechGuide.pdf (pp. 3-5)
- The guide spends most of its 39 pages teaching Inkscape, and estimates under 3 hours to learn it and produce a first drawing. [V] same, p. 8 onward. This is a clear unmet need in document form.

**Lista Workspace Organizer**: two-layer self-adhesive shadowbox foam kit with cutting tool, tracing paper and a planning method. Guide is (c) 2003. [V] https://www.cisco-eagle.com/uploads/Lista-Installation-Instructions/Drawer-Foam-Liner-Use.pdf . Lista also says inserts can be custom made. [S] https://www.cisco-eagle.com/uploads/Lista-Literature/Drawers-Foam-Liner-Flyer.pdf . I found no public Lista layout configurator.

**Vidmar**: no vidmar.com page surfaced; layout or foam service **could not be verified**.

**Proto (Stanley Black & Decker)**: DIY two-colour foam kit DIYBK (black/red), 26-1/4 x 39 in, 1/2 in top + 1/4 in base, with tracing paper. About $110-143 at resellers. [S] https://www.zoro.com/proto-26-14-tool-control-foam-blackred-diybk/i/G2400237/ . Layout service not verified.

**Würth / Metzler OPT-I-STORE**: free-to-use WEB version and offline PRO version; 524 x 350 mm scan area; contour database; dynamic collision monitoring; direct price display to registered customers; LD45 PE foam; laser inscription. Tool height handling not specified. [V] https://www.wuerth-industrie.com/web/en/wuerthindustrie/cteile_management/arbeitsplatz/hartschaumeinlagen/optistore_hartschaumeinlagen.php . Euro market at time of article. [V] https://www.core77.com/posts/145298/OPT-I-STORE-Lets-Users-Easily-Create-Custom-Foam-Inserts

**mySortimo inlay configurator**: phone photo on a printed A4/A3 template with a control measure; auto-recognises tools and size; grip recesses, labels; quantity from 1; LD45 PE, 30-90 mm; min cut radius 2.25 mm, min cut width 4.5 mm, 5 mm floor; max 900 x 600 mm; about 10 working days. Fixed prices, not shown on the page; no export mentioned. [V] https://www.mysortimo.com/en/products/workplace-organisation/inlays

### 1.2 Drawer-layout applications

- **Sonic SFS Drawer Configurator** (9 Oct 2026, free): 163 modules, five foam sizes, exact drawer dimensions, rotate/drag, utilisation bar, works with other makers' toolboxes. Sonic modules only. [V] https://www.aviationpros.com/aircraft-maintenance-technology/mros-repair-shops/press-release/55410534/sonic-tools-launches-new-sfs-virtual-drawer-configurator-to-simplify-toolbox-planning
- **Hazet Drawer Configurator**: shows only inserts that fit the remaining space. [S] https://www.vehicleservicepros.com/directory/equipment/tool-storage/tool-organizers/product/55299430/hazet-drawer-configurator-tool
- **gridfinitylayouttool.com** (andymai; AGPL-3.0; 693 stars): drawer layout, 3D preview, bin designer, baseplate splitting, print list, cloud sync. [V] https://github.com/andymai/gridfinity-layout-tool . It is moving fast into this space:
  - phone scan by QR handoff with bank-card homography, photo stays on device (Jun 2026) [V] https://github.com/andymai/gridfinity-layout-tool/pull/2197
  - asks for tool thickness on import (Nov 2026) [V] https://github.com/andymai/gridfinity-layout-tool/pull/4791
  - height strip for tall tools (Nov 2026) [V] https://github.com/andymai/gridfinity-layout-tool/pull/4825
  - parametric combination-wrench set from a catalogue, and mentions a "shadow board export" (Nov 2026) [V] https://github.com/andymai/gridfinity-layout-tool/pull/5240

### 1.3 Photo-to-outline tools

**Tooltrace.ai**
- Free: 3 active traces. Pro: $8/month, unlimited, enhanced detection, trays, shapes. [V] https://www.tooltrace.ai/
- Gridfinity: STL, 3MF, STEP. Foam: DXF, SVG, STEP. PDF 1:1 size-check sheet. [V] https://www.tooltrace.ai/how-to
- Offsets: 0 / 1.5 / 3 / 4.5 mm, with 3 mm recommended for most tools. [V] same
- Per-tool depth only in Gridfinity mode; **foam has no per-tool depths**. [V] same
- Chrome recommended; no refunds for wrong sizing. [V] same
- The page offers "Order or Cut"; foam order pricing not found. [V] https://www.tooltrace.ai/

**Tracefinity** (MIT, 818 stars, v0.12.0 on 2026-12-18): self-hosted; local or Gemini segmentation; A4/Letter/A3/Tabloid; STL, 3MF, SVG outline; clearance, finger holes, contrast insert. No DXF, STEP or foam mode listed. [V] https://github.com/tracefinity/tracefinity

**Pocketry** (pocketry.xyz; AGPL-3.0; 31 stars; active today): local in-browser; ArUco sheet; raised reference strips; SVG/DXF for shadow boards and CNC; fit-check export; STL/3MF. [V] https://github.com/wcscr/pocketry

**gridfinity-pic-to-bin** (MIT, 3 stars): ArUco template, SAM2 tracing, real parallax compensation, DXF/SVG intermediates, Fusion 360 add-in for STL/STEP. [V] https://github.com/justinhardin/gridfinity-pic-to-bin/blob/master/GUIDE.md

**gridfinity-tracer** (SamShmid; MIT; 0 stars): STL/3MF/STEP; parallax correction only in an API endpoint. [V] https://github.com/SamShmid/gridfinity-tracer

**justinsprangers/ToolTrace** (MIT): offline drawer planner plus tracing; paper, grid mat or 4-point calibration; 3MF/STL/SVG/DXF. [V] https://github.com/justinsprangers/ToolTrace . Unrelated to tooltrace.ai as far as I can tell [I].

**TracetoForge**: printed corner-square sheet or Letter/A4; clearance starts at 0.5 mm; STL, 3MF, SVG, DXF; first export free then $4.99 one time; 12 tools per insert. [V] https://tracetoforge.pages.dev/guide/

**Shadowboxr**: AI outlines, auto-nest, finger pulls, on-device; STL/DXF/SVG/PDF; pay per export (amount not shown); calibration not described. [V] https://shadowboxr.app/

**toolKaiser** (iOS + web): white paper of known size (Letter to A2), auto layout, SVG/DXF/PDF; free listing with "free-tier limits"; 4.3/5 from 11 ratings; v3.0 this week. [V] https://apps.apple.com/us/app/toolkaiser/id1528414619 . Paid price not found.

**ShapeScan**: A4/Letter sheet with four ArUco corner markers; SVG/DXF/PNG/STL; vendor-claimed ±1 mm typical, ±0.5 mm in good light. [S] https://alternativeto.net/software/shapescan/about/ . I could not open its site. Pricing sources conflict (freemium vs free).

**Flatify** (iOS): printed markers incl. printer calibration profile; DXF/SVG; $8.99/mo, $79.99/yr, $249.99 lifetime; flat parts only. [V] https://apps.apple.com/app/id6444910637

**Shaper Trace**: $99 one-time, no subscription; physical frame, 263 x 173 mm usable area; SVG; designed for dark pen on light paper, i.e. trace the tool by hand first. [V] https://shapertools.com/trace . Third-party answer advises against capturing physical objects directly. [S] https://answers.toolstoday.com/6433912/Can-a-1-8-piece-of-molding-capture-my-knives-profiles-for-cataloging-instead-of-tracing-each

**Bambu MakerLab**: I found **no** official photo-to-tool-insert feature, only a user request for one. [S] https://forum.bambulab.com/t/suggestion-for-makerlab-ai-powered-tool-tracing/248739 . Absence not proven.

### 1.4 Case-foam configurators

- **MyCaseBuilder**: desktop app plus phone scan app; auto-trace works on transparent PNG with one shape; scale comes from **one typed length**, plus typed depth. Exports and prices not stated. [V] https://mycasebuilder.com/photo-tracer/ , https://www.mycasebuilder.com/ . Old price points: $83 insert in 2017. [S] https://www.americanrifleman.org/content/product-preview-mycasebuilder-custom-firearm-case-inserts/
- **CasePro Designer** (Cases By Source): photo trace, live price as cavities/foam change; DXF import not mentioned. [V] https://www.casesbysource.com/casepro-designer
- **GunFoam**: phone app guides phone height and levelling, user types the dimensions; last updated 2021. [V] https://apps.apple.com/us/app/gunfoam/id1489232060 . Inserts roughly $79-282 depending on case. [S] https://www.gunfoam.com/foam-inserts/pelican/classic/pelican-1750-custom-foam-insert-only
- **Pelican**: self-design at foam.pelican.com; launch article says flat rates from $45, five-day lead time; undated. [S] https://www.policemag.com/patrol/news/15330593/pelican-launches-design-your-own-custom-foam-site
- **Cobra Foam Inserts**: email a photo; $64.95 per layer flat cutting (limited-time). [V] https://cobrafoaminserts.com/pages/custom-cutouts

### 1.5 DIY foam and shadow boards

- **FastCap Kaizen foam**: closed-cell PE, 24 x 48 in, laminated in 1/8 in peelable layers; black, black/white, black/red; thickness tolerance +3/-1 mm. No design software on the page. [V] https://fastcap.com/product/kaizen-foam . 20/30/57 mm at about $25/$31/$50. [S] https://www.woodcraft.com/products/fastcap-kaizen-foam-57mm-2-1-4-black
- **Shadow Foam**: 100% PE, nine colours, reversible, up to 1200 x 600 mm; starter kit from GBP 15.99; custom size and Technical Conversion Services for industrial jobs. [V] https://www.shadowfoam.com/faqs/
- **Uline 5S toolbox foam**: 24 x 48 in sheet, 2-1/4 in black/red, about $40. [S] https://www.uline.com/Product/Detail/S-24286BL~R/Tool-Storage/5S-Toolbox-Foam-2-1-4-Black-Red
- **Wall shadow boards** (ComplianceSigns, RS Quality, Hillbrush, Nelson-Jameson): form, proof, quote; no public self-service pricing found. [S] https://rsquality.com/custom-5s-tool-shadow-boards.html , https://www.compliancesigns.com/pd/design-a-custom-5s-tool-shadow-board
- **"FoamFit", "ToolGrid", "5S Supply"**: searched; **no matching product or design tool found**.

---

## 2. Calibration, accuracy and parallax

### 2.1 Scale reference by tool

| Reference | Tools |
|---|---|
| Plain paper of known size | Tooltrace, Tracefinity, toolKaiser, gridfinity-tracer, justinsprangers/ToolTrace, TracetoForge (fallback) |
| Printed sheet with markers/squares | gridfinity-pic-to-bin (8 ArUco), Pocketry (4 ArUco), TracetoForge, Flatify, ShapeScan [S], gridfinitylayouttool |
| Printed vendor template | Hoffmann, Sortimo, OPT-I-STORE |
| Bank card | gridfinitylayouttool |
| Rigid frame / light panel | Shaper Trace, OSAAP |
| Typed dimension | MyCaseBuilder, GunFoam |
| Lidar | None found in this category |

Sources are the product links in section 1.

### 2.2 The parallax finding

**The problem is real and quantified.** A sheet sets scale only for its own plane. An edge at height h under a camera at height H is magnified by H/(H - h).
- Measured by the Tracefinity project with an 85.60 x 53.98 mm card at H = 645 mm: flat on the sheet, within 0.4 mm; on an 80 mm support, 13-16% oversize, as predicted. A 15 mm tool is 2.4% oversize from 65 cm. A 75 mm outline is still 5.5% oversize from 1.45 m. [V] https://github.com/tracefinity/tracefinity/issues/257
- A 20 mm tool from 50 cm traces about 4% oversize. [V] https://github.com/SamShmid/gridfinity-tracer
- On a 200 mm wrench, 4% is about 8 mm of length. [I]

**Most tools only tell the user to stand back.** Tooltrace warns that close shots make the camera "see over" tall tools and advises distance plus optical zoom. [V] https://www.tooltrace.ai/how-to . Tracefinity warns under 45 cm; its correction request (#257) was opened 14 Nov 2026 and is **still open**. [V] https://github.com/tracefinity/tracefinity/issues/257 , https://github.com/tracefinity/tracefinity/pull/153

**Industrial vendors route around it manually.**
- Rousseau: for tools over 1 in high, trace on the cardboard by hand and photograph the drawing, to avoid the perspective problem. [V] https://www.cisco-eagle.com/uploads/Rousseau-Assembly/Drawer-ToolFoam-TechGuide.pdf (p. 6)
- Hoffmann: scan a paper cutout for tall items. [V] https://hoffmann-group.com/IN/en/hin/services/configuration/foam-inlays/faq/e/48832
- OSAAP: camera at least 1.5 m away, plus 2x part thickness beyond 1.5 in. [V] https://support.osaap.com/knowledge/image-scanning-troubleshooting

**But it is not unsolved. Do not claim "first" or "only".** Three open-source projects go beyond planar homography:
1. **gridfinity-pic-to-bin** does true height compensation: EXIF focal length plus solvePnP on the markers recovers camera height, and the user's tool height drives a scale-down; it uses half the tool height for some tapers. Merged May 2026. [V] https://github.com/justinhardin/gridfinity-pic-to-bin/pull/2 . I also saw this code in phone_preprocess.py.
2. **Pocketry** and 3. **gridfinitylayouttool** measure scale at the tool's own height using a printed strip laid on top. [V] https://github.com/wcscr/pocketry/blob/main/docs/calibration/object-reference-strip.md , https://github.com/andymai/gridfinity-layout-tool/pull/4825
   - The layout-tool author states testing covered detection, "not real-world accuracy". [V] PR 4825

**Among the commercial products reviewed, none documents tool-height parallax correction.** This is absence of documentation, not proof.

**Residual limits of height correction.** One height is wrong for a tool whose outline forms at several heights; a 70 mm body with a part at 35 mm leaves that part about 2.5% small from 1.45 m. A 10% camera-height error on a 75 mm outline at 65 cm leaves about 1.3%. [V] https://github.com/tracefinity/tracefinity/issues/257

### 2.3 Reported accuracy

- Independent measured data: only the Tracefinity card test above.
- gridfinity-pic-to-bin claims under 0.5 mm scale error over a 160 mm marker span; that is at sheet level. [V] GUIDE.md
- ShapeScan ±1 mm typical is a vendor claim. [S]
- Tooltrace, Shaper Trace, toolKaiser, Shadowboxr, MyCaseBuilder: no numeric accuracy found. [V] on the pages read

### 2.4 User complaints

Thin evidence. I could not reach Reddit threads.
- Tooltrace itself calls sizing errors (wrong paper, parallax, printer auto-scaling) the main cause of traces that do not fit. [S] https://www.tooltrace.ai/how-to
- A blogger found the free tier noticeably less accurate than paid, and $8/month expensive for long-term use; first print still fit well. [V] https://a.wholelottanothing.org/tooltrace-is-kind-of-amazing/
- A LightBurn user's foam cut was right in one axis and too narrow in the other; advice was measure, test in cardboard, use a flatbed. [V] https://forum.lightburnsoftware.com/t/newbie-trouble-accurately-cutting-foam-to-fit-clueless/154023
- Tracefinity users: tools overhanging the sheet get cut off. [V] https://github.com/tracefinity/tracefinity/issues/212 ; request for a thin fit-test plate. [V] https://github.com/tracefinity/tracefinity/issues/261 ; shadows shrinking the detected paper and enlarging traces. [V] https://github.com/tracefinity/tracefinity/pull/234

---

## 3. Product form factors and suggested parametric families

### 3.1 What recurs

- **Socket rails:** twist-lock or loose clips on rails that lock into a tray, 1/4 to 3/4 in drive, 8-18 in long. Tekton [S] https://www.lowes.com/pd/TEKTON-Plastic-Socket-Storage/5014305379 ; Ernst Socket Boss [S] https://www.vehicleservicepros.com/directory/equipment/tool-storage/tool-organizers/product/10784153/ernst-manufacturing-inc-socket-boss
- **Socket post/pocket trays:** labelled sizes, magnetic, drawer or side mount. Olsa [S] https://www.vehicleservicepros.com/directory/equipment/tool-storage/tool-organizers/product/53069316/olsa-tools-3-row-magnetic-socket-holder ; Westling, anodised billet, colour-coded metric/SAE [S] https://www.vehicleservicepros.com/directory/tool-storage/tool-organizers-and-storage-trays/product/20861569/westling-machine-socket-tray-organizer-set
- **Wrench racks:** fixed-count slots (about 4 to 20 tools), magnetic. Ernst [S] https://ricksfreeautorepairadvice.com/wrench-organizer-trays/
- **Modular single-tool holders:** Toolbox Widget, snap-together, 10 lb magnet each, 4-40 mm wrenches, separate angled version for shallow drawers, $14.99-19.99 per kit. [S] https://www.toolboxwidget.com/products/toolbox-wrench-organizer
- **Packout foam:** layered, about 16-3/8 x 12-1/2 x 4-7/8 in, about $25-30. [S] https://zoro.com/milwaukee-tool-customizable-foam-insert-for-packout-drawer-tool-boxes-48-22-8452/i/G201272074
- **Hansen:** not researched to a usable source.
- **Collet racks:** Huot 40-hole ER32, 17 x 9.125 x 2 in, 14-ga steel, sized to drop into Huot cart and tower trays. [V] https://www.penntoolco.com/huot-40-piece-er32-collet-rack-14804/ . 27-hole ER40 on the same footprint. [S] https://penntoolco.com/huot-27-piece-er40-collet-rack-14805
- **Toolholder racks:** 12 x 40-taper plus 12 ER32 plus 12 ER16 in one angled rack; CAT/BT40, HSK63A/F and KM63 variants. [S] https://zoro.com/huot-cnc-tool-storage-14740/i/G711975151 , https://mmsonline.com/products/tool-storage-for-toolholders
- **Industrial drawers:** partitions (rows) and dividers (columns) ordered by code, preconfigured layouts. [S] https://listacabinets.com/blogs/lista-cabinets-blogs/order-lista-drawer-partitions-dividers-custom-drawer-interiors . Collet foam is a separate 1 in single-layer product at Rousseau. [V] Rousseau guide p. 4
- **Vending (Kennametal/WIDIA ToolBOSS):** up to 113 locations and 1,344 compartments, item-level dispensing, calibration tracking, user accountability. [S] https://www.widia.com/content/dam/final/widia/catalogs/toolboss/toolboss-vending-solutions_brochure_en.pdf . CTMS and AutoCrib: not verified.

### 3.2 Families to build [I]

1. Socket: rail, post and pocket variants; drive size, OD table, depth, SAE/metric colour, size label.
2. Wrench: flat nested pocket, vertical slot rack, angled rack for shallow drawers.
3. Long handled tools (screwdriver, plier): cradle, pocket, vertical hole.
4. Hole array: drill bits, end mills by shank, taps, hex keys, punches; numbered index.
5. Taper array: ER11-ER50 collets and R8/5C, with real cone geometry, not cylinders.
6. Toolholder: CAT/BT/HSK/Capto/KM flange support; pitch set by gripper flange and tool diameter.
7. Insert boxes and small-part compartments; partition/divider grid compatible with industrial cabinets.
8. Traced pocket: stepped depths, finger access, tool-up lift.
9. Layered foam tray with lift-out handholds for deep drawers.

Features that recur and should be shared: size label, unit colour coding, magnet pockets, finger relief, drawer-height check, removable modules, spare capacity.

---

## 4. 5S, visual management and FOD control

### 4.1 Standard or regulation

- **OSHA 1910.144** assigns only two colours. Red: fire protection equipment (now reserved), danger, stop. Yellow: caution/physical hazards. Nothing on tool or shadow-board colours. [V] https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.144
- **AS9146** sets FOD prevention program requirements for aviation, space and defense organisations (2017, reaffirmed 2022). Text is paywalled; I did **not** read its tool-control clauses. [S] https://saemobilus.sae.org/standards/as9146-foreign-object-damage-fod-prevention-program-requirements-aviation-space-defense-organizations . Lockheed Martin flows it down by contract. [S] https://www.lockheedmartin.com/content/dam/lockheed-martin/aero/documents/scm/Quality-Requirements/Clauses/q4r_rev5.pdf
- **NAS 412:** full text **not verified**. Boeing lists it alongside AS9146. [S] https://www.boeingsuppliers.com/become/quality/fod
- **USAF tool control** (AEDCI 21-113, implementing the Department's program) says individually shadowed or silhouetted items in a kit must be etched or stamped. The PDF refused my fetch, so this is from a search excerpt only. [S] https://static.e-publishing.af.mil/production/1/arnoldafb/publication/aedci21-113/aedci21-113.pdf

### 4.2 Guidance

- **EPA 5S page:** Set in Order includes "outlining work areas and locations" and "labeled and color coded storage locations". It does **not** mention shadow boards. [V] https://www.epa.gov/sustainability/lean-thinking-and-methods-5s
- **FAA AC 150/5380-5B** (1996, **cancelled**, airport scope): account for hand tools; aids include checklists, shadow boards and cut-out tool tray liners. Its appendix lists shadow boards, shadowboxing, bar coding, tool counters, chits and consolidated kits, and says to stop work and search when an item is lost. [V] https://rosap.ntl.bts.gov/view/dot/12883/dot_12883_DS1.pdf . Good practice reference; not a current requirement.

### 4.3 Convention (vendor or shop practice)

- Two-colour foam, dark top over bright base, so an empty pocket shows. [V] https://sonictoolsusa.com/sonic-foam-system/ , https://www.mysortimo.com/en/products/workplace-organisation/inlays
- No mandated floor-marking palette; use a site scheme compatible with 1910.144. [S] https://www.bradyid.com/applications/floor-marking-standards
- Red = SAE, blue = metric is **Ernst's recommendation**, not a standard. [S] https://www.vehicleservicepros.com/directory/equipment/tool-storage/product/10784153/ernst-manufacturing-inc-socket-boss
- Hierarchical addressing: unique cabinet number then drawer number (Lista example GM-1, GM-2). Every pocket carries a name or number. Item list with name, maker and part number becomes the inventory checklist. Leave spare space in every insert. Slots for chits/ID tags. [V] https://www.cisco-eagle.com/uploads/Lista-Installation-Instructions/Drawer-Foam-Liner-Use.pdf
- Laser engraving of tool IDs to match the customer's system. [V] https://www.snapon.com/Aviation/Aviation-Solutions/Tool-Kitting/Custom-Tool-Kits.htm

**Product wording advice [I]:** say "supports your FOD/tool-control program". Do not say "AS9146 compliant".

---

## 5. Foam fabrication facts

### 5.1 Materials and stock

| Material | Seen in | Thickness / size | Evidence |
|---|---|---|---|
| Closed-cell PE, laminated | Kaizen | 20/30/57 mm; 24 x 48 in; 1/8 in layers | [V] fastcap.com; thickness [S] |
| Non-crosslinked LDPE, 20-40 kg/m3 | Shadow Foam | 30/50/70 mm; up to 1200 x 600 mm; ±5 mm depth tolerance on custom | size [V] FAQ; rest [S] https://shadowfoam.com/products/sf-custom |
| PE LD45, 45 kg/m3 | Sortimo, Würth, Hoffmann | 30-90 mm; Würth lists a 2 mm black top layer (on its cork product range as extracted; recheck) | [V] |
| XPE rigid foam | Hoffmann 2D | 20 mm, 15 mm pockets | [V] FAQ |
| Crosslinked PE | Snap-on | blue/red/black/yellow/grey | [S] |
| Two-layer shadowbox | Rousseau, Proto | 1/2 in cut top + 1/4 in uncut base | Rousseau [V]; Proto [S] |
| EVA, PU | hobby / case foam | varies | no authoritative tool-foam spec found |

Thickness tolerance matters: Kaizen is +3/-1 mm. Never assume nominal thickness for flush pockets. [I]

### 5.2 Laser safety

| Foam | Position | Sources |
|---|---|---|
| PVC / any chlorinated or vinyl foam | **Never.** Releases chlorine-bearing gas; toxic and corrodes the machine | [V] https://fablab.cs.washington.edu/wp-content/uploads/2023/02/Laser-Cutter-Approved-Materials-2022.12.29.pdf ; [V] https://www.drs.illinois.edu/Page/SafetyLibrary/LaserCutters |
| Polystyrene, polypropylene foam | **Avoid.** UW calls polystyrene foam the top cause of laser fires | same two [V] |
| PE / XLPE | **Conflicting.** Trotec calls PE foam very suitable; Shadow Foam says it can be done but recommends hand cutting; one foam shop avoids laser above 1/2 in because it is highly flammable; UW and Illinois list solid HDPE as a fire/melt hazard | [V] https://www.troteclaser.com/en-au/laserable-materials/laser-cutting-foam ; [V] https://shadowfoam.com/blogs/article/can-you-cut-shadow-foam-with-a-laser ; [V] https://cncking.com/custom-foam-drawer-inserts-cnc-laser-cut/ |
| EVA | **Conflicting.** Often listed as laser-safe, but UW groups "EVA, other plastic foams" under chlorine gas, and a makerspace found chlorine in some retail EVA | UW [V]; [S] https://makeitlabsbeta.squarespace.com/blog/test-early-test-often-laser-materials-safety-intro |
| PU | Trotec: suitable. xTool: heavier smoke, ignites faster than PE/EVA | Trotec [V]; xTool [S] https://www.xtool.com/blogs/xtool-academy/laser-cut-foam-1 |

Pure EVA polymer contains no chlorine; the risk is blends and mislabelled PVC. [I, general chemistry]

**App behaviour [I]:** material must be chosen before a laser export; block PVC/unknown; require an SDS acknowledgement for EVA; show a fire/attendance warning for PE and PU; default foam to knife or router.

### 5.3 Process and kerf

- **Router:** specialised spiral bits exist for PE, XLPE and Ethafoam. [S] https://www.amanatool.com/46566-solid-carbide-cnc-foam-down-cut-cutting-square-end-spiral-1-4-dia-x-2-1-4-x-1-4-shank-x-4-inch-long-router-bit.html . Sortimo's 2.25 mm radius and 4.5 mm width suggest a 4.5 mm cutter [I]; OSAAP mills on a vacuum table. [V] tolerance page above. Kerf = cutter diameter; enforce minimum internal radius and slot width.
- **Waterjet:** good for stacking identical parts. [V] cncking page. Pure-water orifice about 0.1-0.4 mm. [S] https://en.wikipedia.com/wiki/Watersaw . **No foam-specific kerf found.**
- **Laser kerf:** generic 0.18-0.28 mm. [S] https://pololu.com/docs/0J24/3 , https://www.purdue.edu/bidc/resources/printing-and-prototyping/laser-cutting-and-engraving/troubleshooting-faqs/ . **Not foam-specific**; foam melts back, so use a test coupon.
- **Knife (drag/oscillating):** kerf effectively zero [I]; no vendor figure found.

### 5.4 Design rules from vendors

| Rule | Value | Source |
|---|---|---|
| Web, 1/2 in foam | 1/4-3/8 in (6.4-9.5 mm) | [V] Rousseau p. 6 |
| Web, 1 in foam | 3/8-1/2 in (9.5-12.7 mm) | [V] Rousseau p. 6 |
| Web, general | 1/2 in | [V] Lista guide |
| Web, deep milled (about 40 mm) | 12 to >20 mm, by depth | [V] Hoffmann FAQ |
| Web, case foam | about 3/4 in | [V] https://www.caseclub.com/?p=60842 (discontinued service) |
| Border | 1 in | [V] Rousseau p. 12; Case Club |
| Floor | 5 mm min | [V] Hoffmann, Sortimo |
| Floor, soft LDPE | about 10 mm | [S] Shadow Foam |
| Finger relief | 1 in circles / 25 mm slot; or one long slot across a row | [V] Rousseau p. 13-14; Hoffmann |
| Clearance per side | 1.5 / 3 / 4.5 mm presets, 3 mm typical | [V] Tooltrace |
| Clearance, 3D print | 0.3-0.7 mm; 1 mm easy drop-in | [V] TracetoForge; gridfinity-tracer |
| Clearance, foam (Rousseau) | "slightly enlarge", no number; tight fit sometimes preferred | [V] p. 11 |

Web should therefore be a function of depth and material, not one constant. [I]

---

## 6. Strongest unmet needs

1. **Trustworthy size for tall tools in a commercial product**, with the uncertainty shown. Three small open-source projects have it; no commercial tool documents it. (2.2)
2. **Open fabrication files from industrial-grade layout.** OSAAP saves to proprietary files; Hoffmann, Sortimo and Würth pages mention only ordering. (1.1)
3. **Foam depth done properly.** Tooltrace foam has no per-tool depth; Hoffmann and OSAAP do, but lock you to their foam. (1.1, 1.3)
4. **Manufacturability checks by material and depth:** web, floor, radius, border, drawer clearance. Today it is a manual circle dragged round Inkscape at Rousseau. (5.4)
5. **Material-aware laser safety.** No design tool reviewed documents one, and the public guidance conflicts. (5.2)
6. **A cheap fit test before cutting.** Tooltrace has a 1:1 PDF; Pocketry has a fit export; Tracefinity has it as an open request. (2.4)
7. **Mixed media in one drawer:** foam, printed bins, dividers and bought racks. Sonic and Hazet handle only their own inserts. (1.2)
8. **5S/FOD output from the same model:** addresses, pocket labels, inventory checklist, revision history. Lista prescribes these on paper; hobby tools do not document them. (4.3)
9. **Vendor-neutral tool outline library.** Snap-on (30,000+), Hoffmann (47,000+) and OSAAP keep theirs inside their own ordering systems. (1.1)
10. **Machine-shop families** (ER tapers, holders, end mills) as parametric parts. Steel racks are fixed size; gridfinitylayouttool has just started with wrenches. (3)

---

## 7. Could not verify

- Full text of NAS 412, AS9146, DAFI 21-101; AEDCI 21-113 beyond a search excerpt.
- Whether any commercial photo tool silently corrects parallax; only documentation was checked.
- Independent accuracy tests of Tooltrace, ShapeScan, toolKaiser, Shadowboxr, Shaper Trace or MyCaseBuilder.
- Reddit complaints; no threads were reached.
- Prices: OSAAP, Hoffmann, Sortimo, Würth, Snap-on, Rousseau, Shadowboxr, toolKaiser paid tier, current Pelican and MyCaseBuilder.
- Foam-specific kerf for laser, waterjet or knife.
- Products named FoamFit, ToolGrid, 5S Supply; a Vidmar layout service; Proto layout service; CTMS; AutoCrib; Hansen; current status of Snap-on TRUE-FIT.
- OSAAP's patent number and scope.
- Pages that refused access (403/404): pelican.com custom foam, gwp.co.uk, bradyid.com, epiloglaser.com, fabbaloo.com, Stanford EHS laser guide.
