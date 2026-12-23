# ToolCrib Organizer: tooling dimension data and data-model needs

Research date: 2026-12-23.

**Status tags**

- **[V]** verified: read directly in the cited page or PDF during this research. The cited document may be a manufacturer or reseller document, not the standard itself.
- **[S]** secondary: seen only in a search-result excerpt, or stated by a reseller, blog or wiki.
- **[D]** derived: arithmetic on [V] or [S] values, or my engineering inference. Not a published figure.
- **NOT VERIFIED**: no source found. No value is offered.

No paid standard (ASME, ISO, DIN) was opened in full. Where a standard is named as the origin of a value, the value came from a manufacturer table that cites it, except the free ISO 1832:1985 and ISO 3364:1997 samples, which were read. Both of those are superseded or older editions.

Several PDFs were read through text extraction, which scrambles some columns. Rows that could not be aligned with confidence were left out or flagged.

---

## 1. Toolholders

### 1.1 Shank and flange dimensions

**CAT (ASME B5.50), inches** [V] ISCAR drawing and table: https://www.iscar.com/eCatalog/Ecat/datafileENM/INFO/CAT.pdf

| Shank | Gauge dia d1 | Taper length L1 (±.005) | Flange OD d6 (±.002) | Dia over pins d5 / pin d | f1 (±.005) | f3 (±.002) | a | Drive slot b | Body dia d8 | Thread G |
|---|---|---|---|---|---|---|---|---|---|---|
| CAT40 | 1.750 | 2.687 | 2.500 | 2.863 / .2756 | .4375 | .750 | .125 | .645 | 1.750 | 5/8-11 |
| CAT50 | 2.750 | 4.000 | 3.875 | 4.238 / .2756 | .4375 | .750 | .125 | 1.02 | 2.750 | 1-8 |

- Half-angle on the drawing is 8°17'50" (7/24 taper) [V].
- Cross-check [V] Parlec: CAT40 gauge 1.75, flange 2.50, thickness .625; CAT50 2.75, 3.87, .625. https://allindustrial.com/content/catalogs/vendors/parlec/files/basic-html/page6.html
- **Apparent disagreement, reconciled** [D]: ISCAR's .750 runs from the gauge plane; subtracting a = .125 gives Parlec's .625 flange thickness. CAT50 OD 3.875 vs 3.87 is rounding.
- Parlec also lists "F" variants with thicker flanges (C40F .711, C50F .691, B30F .865, B40F 1.062) [V]. Flange thickness is therefore not constant within a taper size.

**BT (JMTBA), mm** [V] Tungaloy: https://allindustrial.com/content/catalogs/vendors/tungaloy/files/basic-html/page1050.html

| Shank | Gauge dia d1 | Taper length L | Flange OD D1 | D2 | Flange thickness t1 | t3 | Drive slot b1 | Thread g |
|---|---|---|---|---|---|---|---|---|
| BT30 | 31.75 | 48.4 | 46 | 38 | 20 | 13.6 | 16.1 | M12 |
| BT40 | 44.45 | 65.4 | 63 | 53 | 25 | 16.6 | 16.1 | M16 |
| BT50 | 69.85 | 101.8 | 100 | 85 | 35 | 23.2 | 25.7 | M24 |

- The page prints "unit: in", but the values are plainly millimetres (Parlec BT40 flange 2.48 in = 63.0 mm) [D].
- Cross-check [V] Parlec: BT30 1.25 / 1.81 / .787; BT40 1.75 / 2.48 / .984; BT50 2.75 / 3.94 / 1.378 in. All agree after conversion.
- t3 is not defined in the extracted text. It is probably the V-groove location, but confirm on the drawing before using it.

**HSK (DIN 69893 / ISO 12164-1), mm** [V] Kintek/STI catalog, "Table of dimensions according to DIN 69893": https://stistore.ru/upload/medialibrary/164/1645f3cd70a37284164525b5e45c236c.pdf

| Form | Flange d1 | Taper dia d2 | Taper length l1 | Drive slots |
|---|---|---|---|---|
| HSK-A63 (also C63) | 63 | 48 | 32 | Two key slots at taper end (b1 12.54), plus two flange slots (b2 16, b3 18) |
| HSK-E63 | 63 | 48 | 32 | None; rotationally symmetrical, friction drive |
| HSK-F63 | 63 | **38** | 25 | No key-slot width listed for B/D/F |
| HSK-A40 / A50 / A100 | 40 / 50 / 100 | 30 / 38 / 75 | 20 / 25 / 50 | as A63 |

- HSK-A63 flange: f1 26, f2 42, f3 18, d10 53, d12 72.3 [V] same source.
- Cross-check [V]: ISCAR gives d2 48, l1 32, f1 26, f3 18 for A63, with f2 min 30 or 42 by variant (https://www.iscar.com/eCatalog/Ecat/datafileENM/INFO/4510.pdf). Tungaloy gives 63 / 48 / 53 / 72.3 / 32. TAC Rockford gives f1 26, f2 42, d9 53 for both A63 and F63 blanks (https://tacrockford.com/product/tool-holders/blanks/hsk-f-tool-holder-blanks/part/669.563.063.100/).
- **Disagreement**: a blog states a "50 mm taper" for both E63 and F63 (https://industrialmonitordirect.com/blogs/knowledgebase/hsk63-tool-holder-types-a-b-d-e-f-interchangeability-guide). It conflicts with the DIN-based table. Reject the blog.
- Consequence [D]: A63, E63 and F63 share a 63 mm flange but F63 has a smaller, shorter taper. "HSK63" alone is not a sufficient preset key.

**V-groove included angle**: for CAT and BT, NOT VERIFIED. The ISCAR HSK drawing shows a 60° callout [V]. For CAT, use the gauge-pin data (d5 over a .2756 pin at f1) instead of assuming an angle.

### 1.2 Pull studs / retention knobs

| Taper | Thread | Projection | Source |
|---|---|---|---|
| CAT40 | 5/8-11 | .64 to 1.437 in across listed knobs | [V] https://www.mcmaster.com/pull-studs |
| CAT50 | 1-8 | 1.000 to 1.780 in | [V] same |
| BT30 | M12 x 1.75 | .905 to .921 in | [V] same |
| BT40 | M16 x 2 | .752 to 1.546 in | [V] same |
| CAT40, Haas 45° type | 5/8-11 | 1.264 in (knob dia .589, neck .392, pilot .636) | [V] Dorian: https://www.suncoasttools.com/PDFFILES/Dorian/Dorian-VFlangeTooling.pdf |
| CAT50, Haas 45° type | 1-8 | 1.778 in (knob dia .903, neck .668, pilot 1.026) | [V] same |
| CAT40, Mazak/Fadal type | 5/8-11 | .640 in (knob dia .740) | [V] same |

- Overall length of a CAT40 45° knob is 2.25 in in a Techniks listing, with projection 1.266 in [S] (Zoro excerpt). Dorian's overall-length column was scrambled in extraction and is not quoted per part.
- The Haas pull-stud reference (RD0074) returned HTTP 403 and was not read.
- HSK has no external pull stud; the holder is clamped from inside the hollow shank. A coolant tube can protrude inside the shank [V for the coolant tube, STI].

**Clearance below the gauge plane** [D] = taper length + maximum projection. Assumes "projection" is measured from the small end of the taper, which the McMaster page does not define.

| Taper | Needed depth (add margin) |
|---|---|
| CAT40 | 104.8 mm worst case; 100.4 mm with a Haas-type knob |
| CAT50 | 146.8 mm |
| BT30 | 71.8 mm |
| BT40 | 104.7 mm |
| HSK-A63 / E63 | 32 mm shank |
| HSK-F63 | 25 mm shank |

### 1.3 What a rack should touch

Sources found:

- Huot, the main US rack maker, uses nylon inserts that "protect and securely hold" holders [V] https://www.maritool.com/p20132/40-Taper-Machine-Mount-Rack---Huot/product_info.html . Its HSK63A cart lines each position with nylon grommets [V] https://penntoolco.com/huot-toolscoot-tree-hsk63a-holders-55970
- BIG DAISHOWA: small dings, scratches or debris on the taper worsen quickly and spread to spindles and other holders [V] https://www.bigdaishowa.com/en/node/1390
- Techniks advises anti-rust spray, bagging, and storage on a "correctly tapered rack" [S] (MSC article excerpt; the page itself was unavailable).
- MSC contributors advise a rack that keeps holders separated, and warn against loose storage in drawers [S].

**No manufacturer document was found that says a rack must not touch the taper.** Techniks' wording implies taper-shaped soft sockets are accepted practice. The rule below is therefore an engineering inference, not a cited requirement [D]:

1. Preferred contact: underside of the flange rim or the V-groove, on a soft, clean, replaceable surface.
2. Avoid: hard contact or grit on the 7/24 or HSK taper; the HSK flange face, which is itself a locating face ("hollow taper interface with flange contact surface" is the ISO 12164 title); the pull-stud head; the inside of the HSK shank.
3. Dual-contact CAT/BT holders also locate on the flange face, so treat that face like the HSK face.
4. Available ledge between gauge diameter and flange OD, per side: CAT40 9.5 mm, CAT50 14.3 mm, BT30 7.1 mm, BT40 9.3 mm, HSK-A63 7.5 mm, HSK-F63 12.5 mm.
5. A fork-style rack must handle drive slots and orientation.

### 1.4 Weights

Weights are for the holder alone unless stated. None includes a cutting tool.

| Holder | Weight | Source |
|---|---|---|
| BT30 ER32, 60 mm gauge (Haas) | 1.3 lb / 0.6 kg | [V] https://www.haastooling.com/p/04-0960 |
| BT30 ER32, other brands | 0.685 to 1.45 kg | [S] Haimer, ToolsEngg, Cromwell excerpts |
| CAT40 ER32, 4 in gauge (Haas) | 3.4 lb / 1.5 kg | [V] https://www.haastooling.com/p/04-0011 |
| CAT40 ER32, 100 mm (Haimer) | 1.985 lb / 0.90 kg | [V] https://shop.haimer.com/us/ER-Collet-Chuck-ASME-B5.50-CAT40/40.721.32 |
| CAT50 ER32, 160 mm (Haimer) | 9.26 lb / 4.2 kg | [V] https://shop.haimer.com/us/ER-Collet-Chuck-ASME-B5.50-CAT50/50.722.32 |
| CAT50 ER32, 3 in gauge (MariTool) | 7.2, unit not stated (probably lb) | [V] https://www.maritool.com/p26753/CAT50-ER32-3.0-DUAL-CONTACT-COLLET-CHUCK-TOOL-HOLDER/product_info.html |
| CAT50 ER32, 12 in (TecNara) | 14.81 lb | [S] equipt.com listing |
| HSK-A63 ER32, 130 mm (Haimer) | 1.647 kg | [V] https://shop.haimer.com/en/Collet-Chuck-Type-ER-DIN-69893-1-HSK-A63/A63.024.32 |

- **Disagreement**: two CAT40 ER32 chucks of about the same gauge length are listed at 0.90 and 1.5 kg. Do not treat a single listing as "the" weight.
- Machine limit as an upper bound for a loaded tool: Haas VF-2 class, CT40, 12.0 lb / 5.4 kg [S] (Haas page excerpt; the page returned 403 when opened).
- Commonly quoted 30 lb for Haas CT50: NOT VERIFIED.
- Weight of face mills, boring heads and BT40 holders: NOT VERIFIED.
- Suggested load warning input [D]: user-entered weight, or a deliberately high default (for example the 12 lb machine limit for a 40-taper position), never the light catalog value.

---

## 2. ER collets and nuts

### 2.1 Collets (DIN 6499-B / ISO 15488-B), mm

| Size | Max OD, Techniks | Length, Techniks | OD x length, ISCAR |
|---|---|---|---|
| ER8 | 8.5 | 13 | not listed |
| ER11 | 11.5 | 18 | 11.5 x 18 |
| ER16 | 17 | 27.5 | 17 x **27** |
| ER20 | 21 | 31.5 | 21 x **31** |
| ER25 | 26 | 34 | 26 x **35** |
| ER32 | 33 | 40 | 33 x 40 |
| ER40 | 41 | 46 | 41 x 46 |
| ER50 | 52 | 60 | 52 x 60 |

- [V] Techniks: https://www.marssupply.com/userfiles/AD/documents/TECHNIKS_1132_0000_Catalog.pdf
- [V] ISCAR: https://www.iscar.com/eCatalog/Ecat/datafileENM/INFO/ER.pdf
- **Disagreement**: lengths differ by 0.5 to 1 mm for ER16, ER20 and ER25. Diameters agree. Use the larger length for clearance.
- McMaster lists ER8 at .33 x .51 in, which agrees [S].
- Trap: the collet's maximum OD is about 0.5 to 2 mm larger than its nominal ER number.
- Sealed, tapping and "GB" collets can be longer. Not tabulated.

### 2.2 Nuts, mm

[V] Rego-Fix ER catalog: https://www.productivity.com/wp-content/uploads/2020/04/Rego-Fix-_ER_System-3-25-20-Interactive.pdf

| Size | Standard Hi-Q OD | Length | Thread | Mini (ERM) OD | Length | Thread |
|---|---|---|---|---|---|---|
| ER8 | not listed | | | 12 | 10.8 | M10x0.75 |
| ER11 | 19 | 11.3 | M14x0.75 | 16 | 12.0 | M13x0.75 |
| ER16 | 28 | 17.5 | M22x1.5 | 22 | 18.4 | M19x1 |
| ER20 | 34 | 19.0 | M25x1.5 | 28 | 19.0 | M24x1 |
| ER25 | 42 | 20.0 | M32x1.5 | 35 | 20.0 | M30x1 |
| ER32 | 50 | 22.5 | M40x1.5 | not listed | | |
| ER40 | 63 | 25.5 | M50x1.5 | not listed | | |
| ER50 | 78 | 35.3 | M64x2 | not listed | | |

- Cross-check [V] RedLine nose diameters: ER11 .75, ER16 1.10, ER20 1.34, ER25 1.65, ER32 1.97, ER40 2.48 in. All match the standard ODs. https://productivity.com/wp-content/uploads/2025/03/RL-2024-Toolholders_2.3.2025-FINAL.pdf
- Coolant nuts are longer: ERMC16 is 22.0 mm vs 18.4 for ERM16 [V] Rego-Fix.

---

## 3. End mills, drills, taps

### 3.1 Shanks and tolerance

- DIN 6535 form HA plain carbide shanks use h6 [S] (DIN 6535 abstract excerpt).
- h6 = 0 to minus IT6. IT6 in µm: up to 3 mm 6; over 3 to 6 mm 8; over 6 to 10 mm 9; over 10 to 18 mm 11; over 18 to 30 mm 13; over 30 to 50 mm 16 [V, wiki] https://en.wikipedia.org/wiki/IT_Grade
- Consequence [D]: shank tolerance is negligible beside FDM hole error. The printer/material fit offset dominates.
- Metric shank sizes seen: 6, 8, 10, 12, 16, 20 mm [S]. Sizes 3, 4, 5, 14, 18, 25 and 32 mm are in common use, but no source was read for them.
- Inch shank series (1/8, 3/16, 1/4, 5/16, 3/8, 1/2, 5/8, 3/4, 1, 1-1/4): NOT VERIFIED from a single table.
- Shank diameter is not cutter diameter. Micro tools have oversize shanks, and reduced-shank drills and face mills have undersize ones. Store both.

### 3.2 End mill overall length

- Metric carbide, 6 / 8 / 10 / 12 / 16 / 20 mm: 57 / 63 / 72 / 83 / 92 / 104 mm [V] https://us.pferd.com/en/universal-end-mill-with-sixeight-cutting-edges-uc68-sharp-corner-design-metric
- Inch, 1/2 in shank: 2.5, 3 and 4 in all occur within one manufacturer group (Harvey/Helical/Titan) [S].
- Overall length is a per-SKU property, not a function of diameter. Preset by diameter, ask for length.

### 3.3 Drill gauges

| Gauge | Inch | Gauge | Inch |
|---|---|---|---|
| #1 | .2280 | A | .234 |
| #7 | .2010 | E | .250 |
| #21 | .1590 | F | .257 |
| #30 | .1285 | H | .266 |
| #60 | .0400 | I | .272 |
| #70 | .0280 | Q | .332 |
| #80 | .0135 | U | .368 |
| #97 | .0059 | Z | .413 |

- [V, wiki] https://en.wikipedia.org/wiki/Drill_bit_sizes for #1, 7, 21, 30, 60, 70, 80, 97, A, E, F, Z.
- [V] https://www.mcmaster.com/products/letter-jobbers-drills/ gives all 26 letters. The pairing was inferred from list order, and agrees with the wiki on A, E, F and Z.
- Validation rules: number sizes run **backwards** (#1 largest, #80 smallest); E = 1/4 in exactly; #1 (.228) sits just below A (.234).
- Fractional jobber range: 1/64 to 1 in, by ANSI B94.11M [S]. The full 1/64 series is arithmetic and needs no source.

### 3.4 Drill length

| Drill | Overall | Source |
|---|---|---|
| #80 / #60 / #30 / #7 / #1 jobber | 3/4, 1-5/8, 2-3/4, 3-5/8, 3-7/8 in | [V] https://www.mcmaster.com/products/number-jobbers-drills/ |
| Letter jobber (range on page) | 3-1/4 to 5-1/4 in | [V] McMaster letter page |
| DIN 338, 3 / 6 / 10 / 13 mm | 61 / 93 / 133 / 151 mm (flute 33 / 57 / 87 / 101) | [V] https://www.ruko.de/en/products/twist-drill/214010 |
| Long series DIN 340, 3 / 6 mm | 100 / 139 mm | [V] https://static.datasheets.com/doc/16495340-dormer-a1103-8-ds.pdf |
| Screw-machine (short) 1/4, 1/2 in | 2-1/2, 3-3/4 in | [V] https://www.mcmaster.com/products/drill-bits/specifications-met~asme-b94-11m |

- Full ASME B94.11M length table: NOT VERIFIED (paid standard).

### 3.5 Taps

**ASME-style hand taps** [V] ICS: https://www.icscuttingtools.com/pdfs/Tap-Dimensions.pdf

| Tap | Overall | Shank | Square |
|---|---|---|---|
| #0 to #6 | 1-5/8 to 2 in | .141 | .110 |
| #8 / #10 / #12 | 2-1/8 / 2-3/8 / 2-3/8 | .168 / .194 / .220 | .131 / .152 / .165 |
| 1/4 | 2-1/2 | .255 | .191 |
| 5/16 | 2-23/32 | .318 | .238 |
| 3/8 | 2-15/16 | **.381** | .286 |
| 7/16 | 3-5/32 | **.323** | .242 |
| 1/2 | 3-3/8 | .367 | .275 |
| 3/4 | 4-1/4 | .590 | .442 |
| 1 | 5-1/8 | .800 | .600 |

- Machine-screw rows were partly scrambled in extraction. Recheck them before release.
- **Shank diameter is not monotonic with tap size**: a 7/16 tap has a smaller shank than a 3/8 tap. Never infer it.
- The controlling standard is ASME B94.9-2008, reaffirmed (R2023 listed) [S].

**DIN machine taps, mm** [V] Wegertseder: https://www.wegertseder.com/Download/Techdat/t_6419.pdf ; cross-check [V] RS PRO: https://docs.rs-online.com/1464/A700000015976165.pdf

| Thread | Overall | DIN 371 shank / square | DIN 376 shank / square |
|---|---|---|---|
| M3 | 56 | 3.5 / 2.7 | 2.2 / no square listed |
| M4 | 63 | 4.5 / 3.4 | 2.8 / 2.1 |
| M5 | 70 | 6 / 4.9 | 3.5 / 2.7 |
| M6 | 80 | 6 / 4.9 | 4.5 / 3.4 |
| M8 | 90 | 8 / 6.2 | 6 / 4.9 |
| M10 | 100 | 10 / 8 | 7 / 5.5 |
| M12 | 110 | usually 376 | 9 / 7 |
| M16 | 110 | usually 376 | 12 / 9 |
| M20 | 140 | usually 376 | 16 / 12 |

- The two sources agree on DIN 371 M3 to M10, and on M12 in DIN 376. Hoffmann also gives M6 DIN 376 as 80 mm with a 3.4 square [V].
- The same M8 tap can have a 6 or 8 mm shank depending on the standard. The preset key must include the standard.

### 3.6 End mill and drill sets in the app (read 23 December 2026)

| Set | Table used | Checked against |
|---|---|---|
| Carbide end mills, inch and metric, regular and long | [Millstar](http://www.millstar.com/MillstarCatalog/solid-carbide-catalog-section.pdf) | Read twice with different text extraction |
| High speed steel end mills, inch | [Boss Hog](https://www.drillbitwarehouse.com/product/four-flute-single-end-regular-length-high-speed/) | Not cross-checked |
| Drills: fraction, number, letter | [Irwin](https://assets.unilogcorp.com/187/ITEM/DOC/Irwin_100000670_Catalog.pdf) | Number lengths: [McMaster](https://www.mcmaster.com/products/number-jobbers-drills/). Fractions: [ProEdge](https://www.proedgeind.com/product/fractional-hss-jobber-length-twist-drill-bit/) |
| Drills, metric, DIN 338 | [Tenyu Tool](https://www.tenyutool.com/din338-hss-straight-shank-twist-drill-bit/) | Spot checks against Ruko and Würth |

- Drill shank is taken as the drill size, because these are straight-shank drills. Reduced-shank drills need their own numbers typed in.
- Irwin prints a 1-1/8 in flute for #42 and #43, and Tenyu says 1-1/4. Irwin's number is kept. It changes only the picture.
- No maker was found that publishes plastic case sizes. The app's case sizes are estimates.

---

## 4. Indexable inserts

### 4.1 Decoding (ISO 1832:1985 sample, read directly)

[V] https://cdn.standards.iteh.ai/samples/6481/19f9be01c0a5456c91d9dfbd54bbf1ae/ISO-1832-1985.pdf

- Position 1 shape, 2 clearance, 3 tolerance, 4 fixing/chipbreaker, 5 size, 6 thickness, 7 corner.
- Shape angles: S 90°, T 60°, C 80°, D 55°, V 35°, R round.
- **Metric size** (equilateral shapes) = cutting-edge length with decimals dropped. It is *not* the inscribed circle (IC). Round inserts use the diameter.
- **Inch size** = IC in 1/8 in (4 = 1/2 in; 2.5 = 5/16 in).
- **Metric thickness** = mm with decimals dropped (3.18 = 03). Exception: T prefix, e.g. 3.97 = T3.
- **Inch thickness** = 1/16 in units (3 = 3/16 in = 4.76 mm).
- Symbol X in position 4 means non-standard dimensions. The parser must then ask the user.
- Current edition is ISO 1832:2017, confirmed 2022 [S]. ANSI B212.4 itself was not found; the inch rules above come from ISO 1832 and the Cimco table [V] https://www.cimco.com/documentation/online/cncbook/en/Ch08_InsertDesignations.html

### 4.2 Footprint formulas [D]

With d = IC, r = nose radius, a = corner angle:

- Edge length: l = d / sin(a) for rhombic and square; l = d x 1.732 for triangle.
- Corner distance: m = (d/2 - r) x (1/sin(a/2) - 1).
- Longest extent: rhombic and square = d + 2m; triangle height = 1.5d - r.

Checked against ISO 3364:1997 [V] https://cdn.standards.iteh.ai/samples/23733/1b8d97bdd1584c9b94ec6a034fee61a1/ISO-3364-1997.pdf

| Insert | IC | Thickness s | Edge l | m from ISO | m from formula | Longest extent |
|---|---|---|---|---|---|---|
| CNMG 120408 (432) | 12.7 | 4.76 | 12.9 | unreadable | 3.088 | 18.9 |
| DNMG 150608 | 12.7 | 6.35 | 15.5 | 6.477 | 6.477 | 25.7 |
| SNMG 120408 | 12.7 | 4.76 | 12.7 | 2.301 | 2.301 | 17.3 |
| TNMG 160408 | 9.525 | 4.76 | 16.5 | 13.494 | 13.494 | height 13.5 |
| WNMG 080408 | 12.7 | 4.76 | 8.7 | unreadable | not derived | not derived |

- The formulas reproduce every ISO value that could be read, using r = .794 mm for the nominal "08" corner.
- Fixing hole by IC: 6.35 -> 2.26; 9.525 -> 3.81; 12.7 -> 5.16; 15.875 -> 6.35; 19.05 -> 7.94; 25.4 -> 9.12 mm [V] ISO 3364. Useful for a locating post, but positive (screw-down) inserts have different holes.
- Milling inserts such as APKT are proprietary shapes. Measure them.

### 4.3 Ten-pack box size

**NOT VERIFIED. No standard box dimension was found.** Evidence points to no standard: one packaging supplier (MOCAP) sells many boxes, for example 134 x 53 x 8.2 mm (IB01/B1) and 109.8 x 72.8 x 15.0 mm (IB01/D1), both listed as 1-cell [S] https://datasheets.globalspec.com/ds/5669/MOCAP . The listings do not say whether figures for the multi-cell boxes describe the box or the cell. Sandvik and Kennametal box sizes were not found. Require measured entry.

---

## 5. Sockets and wrenches

### 5.1 Wright Tool, 6-point chrome

[V] Tables on wrighttool.com under /products/sockets-ratchets-attachments/hand-sockets/. Columns there are L, Ds and Dd. The page does not define them; Ds = socket-end OD and Dd = drive-end OD is my reading [D].

**1/4 drive** (https://www.wrighttool.com/products/sockets-ratchets-attachments/hand-sockets/1-4-drive-hand-sockets/1-4-drive-6-pt-standard-hand-sockets-sae-metric/ and `.../1-4-drive-6-pt-deep-hand-sockets-sae-metric`)

| Size | Std L | Deep L | Ds | Dd |
|---|---|---|---|---|
| 1/4 in | 7/8 | 2 | 23/64 std, 3/8 deep | 7/16 |
| 3/8 in | 7/8 | 2 | 17/32 | 17/32 |
| 1/2 in | 7/8 | 2 | 43/64 | 43/64 |
| 6 mm | 22.23 | 50.3 | 9.92 std, 9.53 deep | 12.7 |
| 8 mm | 22.23 | 50.8 | 12.7 | 12.7 |
| 10 mm | 22.23 | 50.8 | 15.08 std, 14.68 deep | same |
| 13 mm | 22.23 | 50.8 | 17.46 std, 18.25 deep | same |

**3/8 drive** (`.../3-8-drive-hand-sockets/3-8-drive-6-pt-standard-hand-sockets-sae-metric/` and `.../3-8-drive-6-pt-deep-hand-sockets-sae-metric/`)

| Size | Std L | Std Ds / Dd | Deep L | Deep Ds / Dd |
|---|---|---|---|---|
| 3/8 in | 15/16 | 37/64 / 21/32 | 2-1/2 | 9/16 / 21/32 |
| 1/2 in | 1 | 23/32 | 2-1/2 | 23/32 |
| 5/8 in | 1 | 55/64 | 2-1/2 | 7/8 |
| 3/4 in | 1-1/8 | 1 | 2-3/4 | 1 |
| 8 mm | 24.13 | 12.17 / 15.88 | 53.98 | 11.94 / 16.51 |
| 10 mm | 24.13 | 15.11 | 53.98 | 14.73 / 16.51 |
| 13 mm | 24.13 | 18.29 | 53.98 | 18.42 |
| 17 mm | 25.4 | 23.37 | 69.85 | 23.75 |
| 19 mm | 25.4 | 25.4 | 69.85 | 25.53 |

**1/2 drive SAE 6-point** (`.../1-2-drive-hand-sockets/1-2-drive-6-pt-standard-hand-sockets-sae` and `...-deep-hand-sockets-sae`); deep length is 3-3/64 in for all sizes

| Size | Std L | Ds | Dd |
|---|---|---|---|
| 1/2 in | 1-1/2 | 47/64 | 7/8 |
| 5/8 in | 1-1/2 | 7/8 | 7/8 |
| 3/4 in | 1-1/2 | 1-1/16 | 1-1/16 |
| 7/8 in | 1-5/8 | 1-3/16 | 1-3/16 |
| 1 in | 1-11/16 | 1-23/64 | 1-23/64 |
| 1-1/4 in | 1-59/64 | 1-21/32 | 1-7/64 |

**1/2 drive metric, 12-point standard, mm** (`.../1-2-drive-12-pt-standard-hand-sockets-sae-metric`): 10 -> 38.1 / 15.45 / 20.64; 13 -> 38.1 / 19.05 / 20.64; 17 -> 38.1 / 24.3; 19 -> 38.1 / 26.99; 22 -> 41.28 / 30.18 (L / Ds / Dd; single value where equal).

### 5.2 Do ODs vary by brand?

| Socket | Brand A | Brand B | Difference |
|---|---|---|---|
| 1/2 dr, 13 mm std | Wright 12-pt: 19.05 socket end, 20.64 drive end, L 38.1 | Hazet 6-pt: 18.8, **22**, 38 [V] https://www.hoffmann-group.com/US/en/hus/p/900-13- | 0.25 socket end, 1.4 drive end |
| 1/2 dr, 22 mm std | Wright 12-pt: 30.18, 30.18, 41.28 | Hazet 6-pt: 30.4, **26**, 41.5 [V] https://hazet.de/en/products/hand-tools/nut-driver/socket/product/ean-4000896042845 | 0.2 socket end, **4.2** drive end |
| 1/2 dr, 20 mm std | Wright 12-pt: 27.78 x 38.1 | McMaster 6-pt: 1-3/32 x 1-1/2 in (27.78 x 38.1) [V] https://www.mcmaster.com/drive-sockets/size~20-mm | none |
| 3/8 dr, 12 mm std | Wright: 17.48 x 24.13 | Snap-on FSM121: letters A 16.5, B 17.2, D 23.8 [V] https://acura.snapon.com/HondaAcura/Catalog/Product/FSM121 (letters undefined on page) | about 0.3 to 1 |
| 3/4 in deep, 1/2 dr | Wright 6-pt: 26.99 x 77.4 | Tekton 12-pt: 1.03 x 3.02 in (26.2 x 76.7) [S] Zoro | 0.8 OD, 0.7 length |
| 1/2 dr, 19 mm deep, length | GearWrench 77 mm [S] | Stahlwille 83 mm [S] | 6 length |
| 3/8 dr, 10 mm, **impact** vs chrome | Wright chrome: 15.11 x 24.13 | Tekton impact: 16.0 socket end, 17.8 drive end, 30.0 long [S] Zoro | 0.9 to 2.7 OD, 6 length |
| 3/8 dr deep, **within Wright** | 3/8 in: L 63.5 | 10 mm: L 53.98 | 9.5 length, same brand |

**Conclusion.** For ordinary chrome sockets, the socket-end OD agreed within about 1 mm in this small sample. The drive end varied by up to 4 mm, length by up to 10 mm, and impact sockets are a separate class. Most comparisons also mix 6- and 12-point parts, so this is indicative rather than a controlled comparison. Presets should be keyed by drive, size, depth class and chrome/impact, with brand as an optional refinement and a measured override always available. A socket generated from a preset should use max(Ds, Dd) plus clearance.

### 5.3 Standards

- ASME B107.110-2019, "Socket Wrenches, Handles, and Attachments". It consolidated B107.1, .2, .5M, .10, .12, .33M and .34 [S] ANSI webstore excerpts. The maximum-OD table was not seen.
- ASME B107.100-2023, "Flat Wrenches" (revises 2020) [V title page] https://www.asme.org/getmedia/175aae2d-2cd3-40aa-b8fe-3579d4e13315/B107-100_2023_ToC.pdf
- DIN 3124 / ISO 2725-1 are cited on Hazet sockets [V]. Their OD limits were not seen.

### 5.4 Wrenches

Wera 6003 Joker imperial, mm: length / open-end width / thickness [V] https://www.wera.de/en/tools/6003-joker-combination-wrench-imperial

| 1/4 | 5/16 | 3/8 | 7/16 | 1/2 | 9/16 | 5/8 | 11/16 | 3/4 |
|---|---|---|---|---|---|---|---|---|
| 105/16/4 | 115/19/4.5 | 125/22/5 | 135/24.5/5 | 160/26/6 | 167/29/6 | 182/35/6.5 | 210/40/7.5 | 230/42/7.5 |

A second brand's table was not found, so cross-brand variation for wrenches is NOT VERIFIED. Long-pattern, stubby, ratcheting and offset wrenches differ by design. Measure or trace.

---

## 6. Metrology

### 6.1 Gauge pins

- ASME B89.1.5 classes, .010 to .825 in, total tolerance: XXX .00001, XX .00002, X .00004, Y .00007, Z .0001, ZZ .0002 in [V] https://www.prattandwhitney.com/Gage_Makers_Tolerance_Chart/ (a chart based on the standard).
- Length 2 in for all listed pins [V] https://www.mcmaster.com/products/class-zz-gauge-pins/
- Sets, .001 in steps [V] same page: .011-.060 (50), **.061-.250 (190)**, .251-.500 (250), .501-.625 (125), .626-.750 (125), .751-.832 (82), .833-.916 (84), .917-1.000 (84).
- Metric sets step .02 mm, e.g. 1.30-4.98 mm (185) [V].
- Plus and minus sets have the same nominal sizes. Store the sign as an attribute.
- Neighbouring pins differ by .001 in, far below FDM accuracy. The hole cannot identify the pin, so the label must [D].
- Factory case dimensions: NOT VERIFIED.

### 6.2 Calipers and micrometers

Mitutoyo ABSOLUTE Digimatic caliper, 500 series, mm [V] https://www.mitutoyo.com/webfoo/wp-content/uploads/D_section.pdf (page D-6)

| Range | L | a | b | c | d | Mass (g) |
|---|---|---|---|---|---|---|
| 0-4 in | 182 | 40 | 21 | 16.5 | 16 | 143 |
| 0-6 in | 233 | 40 | 21 | 16.5 | 16 | 168 |
| 0-8 in | 290 | 50 | 24.5 | 20 | 16 | 198 |
| 0-12 in | 403 | 64 | 27.5 | 22 | 20 | 350 |

- L is overall length. Letters a to d are drawing callouts whose definitions were not visually confirmed. Do not use them for a pocket without checking the drawing.
- Cross-check: McMaster lists 9-1/4 in for 500-196-32 [S], consistent with 233 mm.
- Micrometers: Mitutoyo's B section gives partial data (6.35 mm spindle, 18 to 19.3 mm thimble) [V] https://www.mitutoyo.com/webfoo/wp-content/uploads/B_section.pdf . A full outline was not assembled. Measure or trace.

### 6.3 Indicators and edge finders

- Dial/digital indicator stems: 3/8 in (AGD) or 8 mm (ISO/JIS). Mitutoyo's 543 series offers both, with 9.52 -0.003 and 8 mm stems [V] https://www.mitutoyo.com/webfoo/wp-content/uploads/F_section.pdf . Starrett states AGD .375 in, with 8 mm optional [S].
- Mitutoyo ID-S body about 59 mm diameter [V, drawing callout]. AGD group 2 dials are commonly 2-1/4 in [S].
- Dial test indicator stems: NOT VERIFIED.
- Edge finder Starrett 827A: 3/8 in body, .200 in tip [V] https://www.mcmaster.com/products/edge-finders/manufacturer-model-number~827a/ . 827B: 1/2 in body, .200 in tip [S].
- **Disagreement**: 827A overall length is 2-1/2 in (McMaster) or 3 in (Zoro).

---

## 7. Power-tool batteries

- **Published rail geometry: none found.** Community CAD is drawn from measured packs [S] (GrabCAD, MakerWorld). At least one popular M18 holder has restrictive licence terms [S].
- Milwaukee Electric Tool holds US 12,080,906 B2, "Power tool battery pack receptacle". It covers a receptacle with rail, groove and contact surface features. Google Patents lists it active, adjusted expiry 2042-05-13. It gives no numeric rail dimensions [V] https://patents.google.com/patent/US12080906 . Claim wording was seen only in an excerpt [S].
- US 11,145,929 B2 (battery pack rails, channels, latch) belongs to Techtronic Cordless GP, listed active to 2039. No dimensions [V] https://patents.google.com/patent/US11145929B2/en
- Milwaukee has litigated its lithium-ion patents, including against Snap-on [S] https://www.courthousenews.com/?p=252223
- DeWalt 20V rail patents: not found in one search. That is not evidence of absence.
- Pack envelopes are unreliable even at source. M18 XC5.0 is listed near 4.5 x 3.1 x 2.8-3 in [S]. DeWalt's own site excerpt gives 6.98 x 7 x 3 in for the DCB205 [S], which looks like packaging rather than the pack. M12 XC4.0 is about 3.5 x 2.6 in with no height [S].
- **Suggested position** [D], not legal advice: ship no latch-and-rail receiver preset at launch. Offer a gravity cradle sized from user measurements, use brand names only to describe compatibility, and get a freedom-to-operate opinion before any rail feature. Do not import community battery CAD without checking each licence.

---

## 8. Tool data standards and vendor data

| Item | What it is | Use for us | Source |
|---|---|---|---|
| ISO 13399 | Data dictionary for cutting tools; exchange by STEP Part 21. ISO/TS 13399-3:2021 confirmed 2025; paid | Use the property codes as field names | [S] iso.org excerpts |
| DIN 4000 | "Tabular layouts of properties", series of parts by tool type | Import mapping only | [S] din.de excerpts |
| GTC | Vendor-neutral ZIP package by Sandvik and Siemens, built on ISO 13399, holding parameters and graphics | Best file import target | [V] https://www.sandvik.coromant.com/en-us/support/coroplus-tool-library-support/export-gtc-package |
| MTConnect Part 4.1 | Cutting-tool asset model using ISO 13399 codes; also has Location with types POT, STATION, CRIB and others, and positive/negative overlap | Model for location and oversize-tool logic | [V] https://docs.mtconnect.org/MTConnect_Part_4-1_Cutting_Tools_1-7-0.pdf |
| MachiningCloud | Paid Enterprise API: setup fee, annual access, data allocation; STEP, STL, GTC; documentation only during licensing talks | Partnership, not self-serve | [V] https://m.machiningcloud.com/?p=14313 |
| ToolsUnited (CIMSOURCE) | Multi-brand search; users can download CAM formats, ISO 13399/GTC and DIN 4000 | Accept files the user downloaded | [V] https://info.toolsunited.com/wp-content/uploads/2023/09/ToolsUnited-Flyer-EN.pdf |
| Autodesk/Harvey libraries | Free Fusion tool libraries; Autodesk publishes a Tooling JSON schema | Accept user-supplied Fusion library files | [V] schema link: https://cam.autodesk.com/hsmtools ; rest [S] |

Codes confirmed [V] https://www.dormerpramet.com/ISO-13399 : DC cutting dia, DCON connection dia, OAL overall length, LF functional length, LH head length, BD body dia, LU usable length, APMX max depth of cut, IC, S insert thickness, L edge length, RE corner radius, TDZ thread size. MTConnect adds BDX max body dia, DMM shank dia, DF flange dia, LPR protruding length, WT weight in grams [V].

**Licensing findings**

- No source was found that grants a right to redistribute vendor catalog data. MachiningCloud and ToolsUnited terms of use were not located. Treat bulk import as requiring a contract.
- MTConnect grants a fully paid-up copyright licence to copy the unmodified document, but implementers must also accept an Implementer License or IP Policy [V]. Get that reviewed before claiming support.
- Whether catalog dimension tables (Wright, McMaster and others) may be copied into a commercial product was not researched. Counsel should review before presets ship. Independent measurement avoids the question.

---

## 9. Codes and text

### 9.1 Data Matrix, QR, Micro QR

[V] GS1 DataMatrix Guideline 2.5.1 (2018): https://ref.gs1.org/guidelines/datamatrix . Check the current GS1 General Specifications before release.

| Mark type | Min X | Target X | Max X |
|---|---|---|---|
| Ink-based direct part mark | 0.254 mm | 0.300 | 0.615 |
| DPM-A (laser, chemical etch; connected modules) | 0.100 | 0.200 | 0.300 |
| DPM-B (dot peen; separate modules) | 0.200 | 0.300 | 0.495 |

- These are GS1 healthcare and part-marking application ranges, not physical limits. A 3D-printed code is far outside them, so it is a proprietary internal mark, not a GS1-conformant one [D].
- Data Matrix quiet zone: 1 module on all four sides [V] same source.
- QR quiet zone: 4 modules; Micro QR: 2 modules [V] https://www.qrcode.com/en/codes/microqr.html
- Micro QR capacity: M2 (13x13) up to 6 alphanumeric; M3 (15x15) 14; M4 (17x17) 21, at error level L [V] same page.
- Data Matrix capacity, alphanumeric: 12x12 6; 14x14 10; 16x16 16; 18x18 25; 20x20 31 [V] GS1.
- DENSO WAVE recommends at least 4 printer dots per module and sizing to the scanner [V] https://www.qrcode.com/en/howto/cell.html
- ISO/IEC 29158 is the direct-part-mark **quality grading** standard, formerly AIM DPM / TR 29158. A 2025 edition exists [S] din.de excerpt. It does not set a minimum module size as far as the sources show.

### 9.2 3D-printed codes, 0.4 mm nozzle

All sources here are maker or vendor guides; no controlled study was found.

| Module | Source |
|---|---|
| 0.8 mm minimum | [S] https://siraya.tech/blogs/news/how-to-3d-print-a-qr-code |
| 1.0 mm minimum | [S] https://kingroon.com/blogs/3d-printing-guides/how-to-generate-design-and-3d-print-qr-codes |
| 1.2 mm or more | [V, vendor blog] https://blog.printpal.io/how-to-3d-print-a-qr-code-that-actually-scans/ |

Printed size including quiet zone [D]:

| Code | Modules with quiet zone | At 0.8 mm | At 1.2 mm |
|---|---|---|---|
| Data Matrix 14x14 | 16 | 12.8 | 19.2 mm |
| Data Matrix 16x16 | 18 | 14.4 | 21.6 mm |
| Micro QR M3 | 19 | 15.2 | 22.8 mm |
| QR version 1 (21x21) | 29 | 23.2 | 34.8 mm |

- Suggested default 1.2 mm, warn below 1.0, block below 0.8, two-colour dark on light [D]. Validate with your own prints.
- Phone-camera support for Data Matrix and Micro QR: NOT VERIFIED. Test before choosing over standard QR.
- Printed labels in a recess avoid the size problem.

### 9.3 Text

| Guidance | Source |
|---|---|
| Minimum detail 1.2 mm with 0.4 mm nozzle | [V] https://ms-kb.msd.unimelb.edu.au/the-fablab/3d-printing/fdm/modelling-for-fdm |
| Stroke at least 2x nozzle (0.8 mm); height about 4.5 mm bold, 6 mm regular | [S] https://3dprintcalcs.pages.dev/design/text-emboss-calculator/ |
| Text under about 2.9 mm failed in a test print | [S] https://makerworld.com/models/49380 |
| 0.8 mm embossed, 0.4 mm engraved minimum | [S] https://midlands3d.tawk.help/article/design-guide-quick-reference |

These conflict. Suggested default [D]: bold sans, height 5 mm or more, stroke 0.8 mm or more, warn below 4 mm. Authoritative Hubs, Prusa or Protolabs figures were not retrieved.

---

## 10. Data-model needs

1. **Every dimension carries provenance**: value, unit as published, source URL, status (standard / manufacturer / measured / estimated), date, and min/max where sources disagree.
2. **Geometry as a stepped revolve profile**: ordered list of (diameter, length) segments. It covers sockets (Ds, Dd), holders, collets, taps, drills and pins with one structure. Prismatic tools use a traced outline plus thickness.
3. **Separate three things**: nominal designation (search and label), physical envelope (max material), and fit clearance (printer, material, retention style).
4. **Preset keys**
   - Holder: taper family + size + form, plus flange variant; then nut OD, gauge length, pull-stud projection, weight.
   - Collet: ER size + type. Nut: ER size + standard/mini/coolant.
   - Tap: thread + standard (ASME, DIN 371, DIN 376).
   - Drill: gauge system + size + length series.
   - Insert: parsed ISO/ANSI code -> shape, IC, s, r; "X" or unknown shape falls back to measured.
   - Socket: drive + size + depth class + chrome/impact + optional brand.
   - Gauge pin: range + step + sign + class.
5. **Contact zones on each tool**: preferred support, allowed soft contact, keep-out. Needed for tapers, HSK faces, cutting edges and lapped surfaces.
6. **Clearance volumes separate from the body**: pull stud, finger access, lift-out height, nut wrench, neighbouring flange or cutter.
7. **Mass with confidence level**, for shelf load and tip-over warnings. Unknown mass must show as unknown.
8. **Unit handling**: store exact inch fractions and gauge names as entered, and compute in mm.
9. **Optional ISO 13399 codes** alongside internal names, so GTC and MTConnect mapping stays possible.
10. **Location identifiers** modelled on MTConnect: type, index, and overlap for oversize tools.

### Preset, preset with override, or measured

| Preset is safe | Preset with visible override | Must be measured or traced |
|---|---|---|
| CAT40/50, BT30/40/50 and HSK shank and flange | Holder gauge length, body OD and weight | Loaded tool assembly length and mass |
| ER collet OD and length (use the larger) | ER nut (standard, mini, coolant) | Insert boxes of any brand |
| Drill gauge diameters; DIN 338 lengths | Jobber lengths, end mill lengths | Reduced-shank and special tools |
| DIN 371/376 taps M4 to M10 | ASME taps; pull-stud projection | Batteries and chargers |
| ISO-coded C, D, S, T, V turning inserts | Chrome sockets | Impact sockets, wrenches, pliers, ratchets |
| Gauge pins (diameter, 2 in length) | 500-series caliper length; indicator stem | Micrometers, caliper outline, dial test indicators, instrument cases |

---

## 11. What could not be verified

- Text of ASME B5.50, B94.9, B94.11M, B107.110, B212.4, B89.1.5; ISO 12164-1, 15488, 29158; DIN 6499, 338, 371, 376. Values come from manufacturer tables.
- CAT and BT V-groove included angle; meaning of BT dimension t3.
- Haas pull-stud and tool-weight pages (HTTP 403); the 30 lb CT50 figure.
- BT40 holder weight; weight of any loaded assembly.
- A manufacturer statement on which surfaces a rack may contact.
- Inch shank-size series and inch end mill length table; full jobber length table.
- Ten-pack insert box dimensions for any cutting-tool brand; WNMG and milling-insert extents.
- Snap-on, Milwaukee and DeWalt socket tables; ASME and DIN socket OD limits; wrench variation by brand.
- Micrometer outline, dial test indicator stem, pin-set case sizes.
- Battery rail geometry, M12 height, DeWalt pack envelope, DeWalt rail patents.
- MachiningCloud, ToolsUnited, Autodesk and Harvey data-reuse terms.
- Phone support for Data Matrix and Micro QR; any controlled test of FDM code or text limits.
- Not covered by a source search: Kennametal and Lyndex-Nikken dimension sheets, which were in the suggested source list.
