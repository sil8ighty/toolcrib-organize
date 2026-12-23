# Stage 0 results

23 December 2026, measured on one Windows 11 PC with 32 processor threads.

## What works

- **Bins:** size in grid cells or exact lengths, compartments with uneven widths, fixed, lowered or slide-in dividers, scoops, sloped floors, label tabs, raised, engraved or second-color text, finger cutouts, hexagon vents, stacking lip, lids, half-size and light feet, magnets and screws.
- **Socket, wrench and collet organizers** from one size table.
- **Sizing:** any value you type is kept. Sizes between two known values are scaled in proportion. Several sizes can be given one shared value.
- **Files:** STEP, STL and 3MF, saved only when four checks pass.
- **Offline:** opens and exports with no internet after the first visit.

## Pass marks set in the review

| Pass mark | Result |
|---|---|
| Edits feel immediate | Met on this PC. A bin edit shows in about 45 ms. The exact solid follows in about 1 second. Not tried on an ordinary laptop. |
| STEP opens cleanly in SolidWorks, Fusion and ToolCrib CAD | Partly met. Six samples opened in FreeCAD as valid solids, with volumes within 0.0001%. The three named programs have not been tried. |
| Photo error is known | Not started. It needs photos of tools with known sizes. |
| Two OpenCASCADE builds compared | Not done. The first one, occt-wasm, met the need, so cadrum was not tried. |
| 30-pocket insert | Geometry only, with no screen for it. Preview about 0.16 seconds, exact solid 1.5 seconds. |

## Random designs

Each design is built in both engines, exported, read back and checked. Tools must not touch the organizer, and slide-in dividers must slide in.

The first runs found faults that are now fixed: labels left floating when dividers were lowered, a tab left loose by a back cutout, rows of wrenches overlapping, dividers that could not pass the stacking lip or follow a sloped floor, and a print mesh that was not closed. The final run built 195 designs with no faults. Run it again with `sh web/scripts/check-all.sh`.

## How accurate the tools are

- 231 tools in 15 sets (425 in 30 since [Stage 1](STAGE-1-RESULTS.md)) come from the makers' published tables. Each keeps its source address, the date it was read and the figure as printed.
- **Not published:** box-end diameter and shank width on wrenches. The app marks these as estimates and asks you to measure. The 15 degree box-end offset is not drawn.
- **Scaling is a good guess, not a measurement.** For Wright 3/8 drive sockets, scaling from 10 to 19 mm was within 0.37 mm of the published diameters. For 1/2 drive 12-point sockets it was off by up to 2.45 mm, because the small sizes share one diameter. Entering that shared run fixes it.
- Brands differ. A set from another maker needs its own table or your measurements.

## Not built yet

As of Stage 0 (baseplates and drawer layout came later, see [Stage 1](STAGE-1-RESULTS.md)): baseplates, drawer layout, foam inserts, photo tracing, more tool types, and the installed desktop app. Nothing has been test-printed.
