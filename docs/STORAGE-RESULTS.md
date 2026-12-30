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
| Bin tab, "Start from" | Stacking bin, slotted cutter tray, desk tray, pen and tool cup, Gridfinity bin |
| Boxes tab | Screw-top canister, tip-out bin, hinged case, with a slider that opens each one |

## Checks

`web/scripts/fronts.ts` and `web/scripts/boxes.ts` build random designs in both engines and move the parts.

| Check | Result |
|---|---|
| Canister: unscrews without touching, holds against a straight pull, gap between threads as asked | 36 built, 0 faults |
| Tip-out bin: swings without touching, stops, lifts out, can't be pulled out unlifted, stacks | 78 built, 0 faults |
| Case: latch snaps and holds, lid turns 180 degrees, step around the rim lines up | 131 built, 0 faults |
| Bins with open fronts, cards, plates, bins stacked on top | 45 built, 0 faults |
| All other designs, drawers, tip-up trays, fit max, foam | 116, 223, 1,704, 35, 48, 0 faults |

## Limits

- Nothing here has been printed. Thread gap (0.3 mm), latch snap (0.3 mm), hinge play and plate fit are
  starting values to confirm on a real printer. Each can be changed, except the hinge play.
- How long the latch lasts is not known. The check only shows that it has to flex to open.
- The canister is not claimed to be watertight or airtight, with or without a gasket.
- Boxes can't be placed in a drawer layout, and the tip-out bin has no Gridfinity feet.
- A STEP file holds one of each part. A wide case needs its latch printed twice.
- The exact engine takes 2 to 3 seconds for a canister lid with grip grooves.
