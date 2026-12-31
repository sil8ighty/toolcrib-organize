# Storage shapes: what was built and checked

December 29, 2026.

## Where the ideas come from

Eight MakerWorld models were read as a list of what people want: seven "ROOK" models by 3D Mieks and
Slotfinity by Kyle Lucy Designs. All eight are under MakerWorld's Standard Digital File License, which bars
sharing, derivative works and any use that charges money without permission. **No file, code, name or
styling from them is in this app.** The shapes below are our own geometry for the same everyday jobs.

## What is new

| Where | What |
|---|---|
| Bin tab | Open front, slide-in label card, grip grooves, slotted lanes with movable labeled plates |
| Bin tab, tiles at the top | Gridfinity bin, parts bin, slotted tray, tray, cup |
| Boxes tab | Screw-top canister, tip-out bin, hinged case, with a slider that opens each one |
| Shapes | Round, hexagon, octagon, rectangle, oval, half hexagon and triangle. A tip-out bin is shaped as seen from the front |
| Neighbors | Shows how several of the same box stand together, half a millimeter apart |
| Textures | Ribs, bands, diagonal, diamond, hexagon, triangle, square, bricks, parquet, basket, chevron, cubes, tread, pills and studs on bins and boxes |
| Text | On all four sides and the lid of a bin, the lid and front of a canister or case, and the front of a tip-out bin |
| Fonts | Six to choose from, for bins, tool holders, boxes and foam |

Textures are cut into the wall, so the outside size never changes and 0.7 mm of wall stays behind them. They fill
a side or front in its own shape, with a plain edge around the outline, the finger notch and any text.

On a hinged case one pattern goes all the way round, corners and back included, carries on from the base across the
lid, and covers the top. It leaves a plain place only around each hinge, latch and text. Added December 31, 2026.
The drawer unit, round cups and separate lid textures are in [HOLDERS-RESULTS.md](HOLDERS-RESULTS.md).

## Checks

`web/scripts/fronts.ts` and `web/scripts/boxes.ts` build random designs in both engines and move the parts.

| Check | Result |
|---|---|
| Canister: unscrews without touching, holds against a straight pull, gap between threads as asked | 36 built, 0 faults |
| Tip-out bin: swings without touching, stops, lifts out, can't be pulled out unlifted, stacks | 78 built, 0 faults |
| Case: latch snaps and holds, lid turns 180 degrees, step around the rim lines up | 131 built, 0 faults |
| Bins with open fronts, cards, plates, bins stacked on top | 45 built, 0 faults |
| All other designs, drawers, tip-up trays, fit max, foam | 116, 223, 1,704, 35, 48, 0 faults |

Shapes, textures, text and fonts (`web/scripts/shapes.ts`, `web/scripts/glyphs.ts`), after the last fixes:

| Check | Preview engine | Both engines |
|---|---|---|
| Canister, with its neighbors | 220 built, 0 faults | 14 built, 0 faults |
| Tip-out bin, with its neighbors | 679 built, 0 faults | 36 built, 0 faults |
| Case, with its neighbors | 247 built, 0 faults | 9 built, 0 faults |
| Bins | 130 built, 0 faults | 27 built, 0 faults |
| Every keyboard character in six fonts | | 564 checked, 0 faults |

Hinged case after the texture was made to go all the way round (`web/scripts/wrap.ts` checks the pattern itself):

| Check | Result |
|---|---|
| No bare stretch on the way round, same pattern across the lid, top covered | 558 built, 0 faults |
| Moving parts and neighbors, preview engine | 285 built, 0 faults |
| Moving parts and neighbors, both engines | 26 built, 0 faults |

These found that the deepest hexagon with the roundest corners had a front that folded over itself. Its corners now stop just short of that.

The same runs found an older fault, now fixed: a case with large corners could get two latches that ran into each other.

Random designs found another, also fixed: the exact engine could get a bin with lowered dividers and a plain rim wrong,
so its export was refused. The opening above the dividers now has the same corners as the compartments, and the
compartments are cut out first. `web/scripts/lowered.ts` checks bins like that: 556 built, 0 faults.

## Limits

- Hexagons, half hexagons, triangles and rectangles fit together with no gaps beyond the half millimeter.
  Circles, ovals and octagons leave open spaces.
- The thread and opening of a canister are round in every shape.
- Hinges and latches stand out in front and back, so many cases only fit together side by side.
- Only rectangular tip-out bins have rails that join them.
- A very fine texture on a large part is made coarser, and a note says so. The exact engine takes up to
  11 seconds for a texture on a round box or a hinged case. The default case takes about 6.
- On a hinged case the texture is at most as deep as the thin rim of the lid or its top allows: 0.7 mm with 3 mm walls.
- The top of a lid prints against the bed, so its texture is bridged over. This has not been printed.

- Nothing here has been printed. Thread gap (0.3 mm), latch snap (0.3 mm), hinge play and plate fit are
  starting values to confirm on a real printer. Each can be changed, except the hinge play.
- How long the latch lasts is not known. The check only shows that it has to flex to open.
- The canister is not claimed to be watertight or airtight, with or without a gasket.
- Boxes can't be placed in a drawer layout, and the tip-out bin has no Gridfinity feet.
- A STEP file holds one of each part. A wide case needs its latch printed twice.
- The exact engine takes 2 to 3 seconds for a canister lid with grip grooves.
