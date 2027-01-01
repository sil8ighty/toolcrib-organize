# Wall backs, tool rail and stepped stand

Built 2026-12-31. All shapes are our own.

## What was added

- **Hangs on**: bins, sockets, collets, cutters, slanted racks, the stepped stand and the drawer unit can go on screws, a
  French cleat or a pegboard. The back adds 5 mm for screws and 7 mm for hooks, and a set depth includes it.
- **Hooks** are separate parts that slide into dovetail slots in the back. They print on their sides, so no layer line
  crosses the bend that carries the load and the holder needs no supports. The holder's weight rests on their tops.
- **Tool rail**: a shelf with holes for screwdrivers, slots for pliers, chisels and files, and open slots for hammers and
  wrenches, whose heads sit 2.5 mm below the top. Wrenches and hand tools can be sent to it from their tabs.
- **Stepped stand**: rows that rise toward the back, for bits, drivers, pens, phones and small cups.

Cleat boards can be 9 to 40 mm thick. Pegboard holes must be 25.4 mm apart, 4.7 to 10 mm wide, in a board 2 to 8 mm thick.

## Checks

`node scripts/wall.ts <first seed> <count> [seconds] [quick|full] [kind]` builds random ones and checks that tools touch
nothing, hooks slide in and can't pull out, every hook carries weight, cleat hooks rest on the board and clear the wall,
and pegboard hooks swing into a board with real holes.

| Check | Result |
|---|---|
| `wall.ts`, 18 batches on new seeds, 10 of them in both engines | 3,333 built, 0 faults |
| `cargo test --release` | 94 passed |
| `check-all.sh` | 124 designs, 0 faults |
| `drawers-all.sh` | 140 drawers, 1 fault that the version before has too (seed 3007004), fixed below |

The runs found these, now fixed: pegboard hooks caught on the board as they swung in, square blades touched the rounded
corners of their slots, round handles with a smaller front-to-back size sat in the back plate, and long labels passed the
edge of a stand.

## Two older faults, fixed afterwards

- **Letters past the edge.** Slashes, brackets and letters such as g reach past the capitals, but only the capitals' height
  was reserved. Big labels and titles could stick out up to 2.3 mm. The space now fits the real letters, and a label that
  would cross the left or right side gets smaller.
- **Flat trays on a baseplate.** A bin half a cell wide at the end of the plate, stretched to the wall, kept that odd width
  when the drawer grew. It now gets half-size feet and goes back to the wall if there is room.

New check: `node scripts/labels.ts <first seed> <count> [seconds]`. After both fixes, on new seeds: 2,771 holders with
letters inside their edges, 2,643 wall holders, 119 drawers and 101 other designs, 0 faults, and 96 unit tests passed.

## SKÅDIS, openGrid and magnets

Added later the same day.

- **SKÅDIS**: a hook with a 4.4 mm neck for the 5 by 15 mm slots. It goes in level and drops 7 mm behind the board, and a
  second tab uses the slot 40 mm below when the back is tall enough. It needs 5 mm free behind the board.
- **openGrid**: our own snap, 3.8 mm deep, so it fits Full (6.8 mm) and Lite (4 mm) boards. A solid lip at the top takes the
  pull, and a catch on a thin wall at the bottom clicks in. It prints with the board side down. openGrid is by David D, under
  CC BY 4.0, and the app credits it. None of the non-commercial generator code was used.
- **Magnet back**: pockets in the back for steel, in two rows.
- **Magnet pockets underneath**: every flat bin, holder, linked block, canister, hinged case, drawer unit and closed
  baseplate. The tip-out bin has them in its back. At least 1 mm of plastic stays over each pocket, so thin floors get
  thicker. Pockets keep clear of drain holes, links and the label card slot. Magnets in Gridfinity feet work as before.

Not given pockets: screw-on and hinged lids, drawers, dividers and foam.

`node scripts/magnets.ts <first seed> <count> [seconds] [quick|full] [kind]` puts a magnet in every pocket and checks the
plastic around it. `wall.ts` now also hangs holders on a SKÅDIS board and on both openGrid boards, tilting each snap in.

| Check, final code except as noted | Result |
|---|---|
| `magnets.ts` | 2,687 parts with 20,291 pockets, 0 faults |
| `wall.ts`, all backs | 733 built, 0 faults |
| `check-all.sh`, `drawers-all.sh` | 109 designs and 139 drawers, 0 faults |
| `cargo test --release` | 101 passed |

After the last of these the magnet back was made taller. Backs and unit tests were run again, the other checks were not.

This also turned up an older fault: about 1 in 4,300 hinged cases had a hinge eye that did not join the wall in the mesh.
After the fix, 6,807 random cases had none.

## Limits

- **Nothing here has been printed or loaded.** No weight limit is known, and the app gives none. Test with weight before selling.
- Hook clearance (0.25 mm) and the fit in pegboard holes are starting values.
- Tool sizes are typical, not any maker's. The app marks them as estimates.
- Wrench racks, linked blocks and hand tool trays don't hang, because their tools stick out too far. They use the rail.
- Labels on a rail are on its front, so two colors need a printer that changes filament by itself.
- A rail can't be placed in a drawer. Other wall holders lose their back when added to one.
- openGrid snaps and SKÅDIS hooks follow published sizes from people who measured the boards, not a maker's drawing. Try one
  on a real board before printing many.
