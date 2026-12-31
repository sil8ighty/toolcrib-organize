# Holders, trays and drawers: what was built and checked

December 31, 2026.

The ideas come from photos the user sent. They were read as a list of jobs to do. **No file, name or styling from
them is in this app.** Every shape is our own geometry.

## What is new

| Where | What |
|---|---|
| Wrenches, Sockets, Collets, standing cutters, Hand tools, Slanted rack | Print in pieces that fit the printer. No cut goes through a tool or its number. On Gridfinity feet the baseplate holds the pieces in line; flat ones get loose printed links underneath |
| Wrenches, Sockets | A button for every size, metric or inch, to make a set that skips sizes or doesn't |
| Wrenches | Linked blocks, one Gridfinity unit each: small holds three, medium two, large one |
| Sockets | Lying down in round grooves, with the numbers in front |
| Hand tools (new tab) | Screwdrivers, extensions and ratchets in a fitted tray, every other one turned round, with a finger channel. Or shafts across linked blocks |
| Slanted rack (new tab) | Leaning dividers for pliers and flat things: any number of slots, lean, height, notch, tips in a second color |
| Bin | Round cups with numbers in the bottoms. Joined ones become long slots. Four ready-made layouts |
| Boxes | Drawer unit: up to ten drawers in a housing with Gridfinity feet, magnet holes and a lip that holds a bin |
| Boxes | The lid and the base of a case or canister can have different textures, or none |

## Checks

All in both engines unless it says otherwise. Each run uses random designs.

| Check | Result |
|---|---|
| `holders.ts`: pieces fit the printer, nothing touches, links sit in their sockets | 106 holders, 0 faults |
| `trays.ts`: cups, hand tool trays and blocks, slanted racks | 294 built, 1 with a fault, fixed as below |
| `trays.ts quick`: the same in the preview engine only | 2,763 trays, 4,047 sets of blocks, 868 cup trays, 2,349 slanted racks, 0 faults |
| `boxes.ts`: drawers slide without touching, can't lift out or push through, a bin sits on top | 62 drawer units, 0 faults |
| `boxes.ts`: canisters, tip-out bins and cases again | 75 built, 0 faults |
| `patterns.ts`: every texture on every kind of box | 105 built, 0 faults |
| `wrap.ts`, `shapes.ts`, `fronts.ts`, `lowered.ts`, `tip.ts` | 110, 16, 12, 26 and 1,704, 0 faults |
| `check-all.sh`, `drawers-all.sh` | 83 designs and 132 drawers, 0 faults |
| Unsplit holders against the version before | 2,800 the same |

The runs found these, now fixed: a part sunk less than 0.6 mm got no groove, long names on slim tools passed the edge
of the tray, and thick handles in blocks side by side could meet.

Later the same day the Hand tools tab got more extensions, swivels, ratchets and torque wrenches, 31 tools in all. The exact
engine then lost a groove in 2 of 54 trays: a very shallow round groove with a chamfered edge was drawn inside out, so
the export was refused. Fixed, with a test. After that 153 trays and 50 sets of blocks in both engines had 0 faults.

## Limits

- **Nothing here has been printed.** Link fit (0.15 mm), drawer play (0.4 mm a side) and all clearances are starting values.
- The sizes of screwdrivers, extensions and ratchets are typical, not any maker's. The app marks them as estimates.
- A tool can't be split front to back, so a tray for tools longer than the printer has to become linked blocks.
- Blocks need a shaft at least 43 mm long, so a stubby or a short ratchet needs a tray.
- The housing of a drawer unit bridges over each drawer. Without feet it prints on its back instead.
- Drawers have no stop, so they can be pulled all the way out.
- A drawer unit is on the Boxes tab, and boxes can't be placed in a drawer layout.
- Holders have no texture on their outside, and a hand tool tray has no pockets for tools that stand.
