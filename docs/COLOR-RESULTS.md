# Colored sections and schemes

Built 2026-12-31. Not opened in a real slicer and not printed yet.

## What was added

- **Colors** section on every organizer and box. Each section a design has gets its own row: body, base, rim, labels or text,
  pattern, lid, latches, drawers, drawer pulls, bucket, dividers, label card, plates, links and wall hooks.
- **Eight schemes** of three filaments each, for one design or for a whole drawer. Baseplates have their own color.
- A rim or base color has a depth in mm. Colored raised letters are their own piece on top. Colored cut letters and patterns
  are filled level with the surface, so they share layers with the body and need a printer that changes filament by itself.
- Coloring a design doesn't change its outside size.
- Older projects open with the same look: the two "2-color" label styles became a label color.

## Files

| Export | Colors |
|---|---|
| 3MF for Bambu Studio and OrcaSlicer | filament number for each section |
| 3MF for PrusaSlicer | filament number for each section |
| STL | one color |
| STEP | sections are separate solids |

The slicers take the filament numbers from the file, not the colors. The export sheet lists the filaments in order, and the
same colors must be set in the slicer. This comes from reading the slicers' source code (Bambu Studio 2.2.0, OrcaSlicer 2.3.1,
PrusaSlicer 2.9.4).

## Checks

`node scripts/colors.ts <first seed> <count> [seconds] [quick|full] [kind]` colors random designs and checks that the sections
fill the plain design with no overlap or gap, and that both 3MF kinds read back with the right filament for each section.
`full` also builds them in both engines.

On the finished code, 0 faults in each: `colors.ts` (20 batches, 3 of them full), `drawers-all.sh`, `wall.ts`, `magnets.ts`,
`boxes.ts`, `fronts.ts`, `patterns.ts` (all shares), `wrap.ts`, `shapes.ts`, `holders.ts`, `trays.ts`. `cargo test --release`: 104 passed.
`check-all.sh`: 55 designs, 0 faults. `labels.ts`: 287 holders, 0 faults.
