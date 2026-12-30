# Stage 1 results so far

23 December 2026, on the same Windows 11 PC as Stage 0. Covers the parts of Stage 1 asked for: baseplates, drawer layout by hand or by numbers, bins of any size, labels on top, edge finishes, leaned wrenches, collet labels, end mill and drill organizers, and colored rims. The foam workspace has its own page, [FOAM-RESULTS.md](FOAM-RESULTS.md).

## What was added

- **Drawer:** enter the inside size, add organizers, then drag, turn, copy or remove them. Open cells can be filled with bins. The app checks for overlaps, height and printer size.
- **Drawing and resizing:** draw a bin by dragging across open space, or click to fill that space. Drag any side or corner of a bin to resize it, and its neighbors can shrink or grow to match. Grow, Split and Remove work on the selected bin. The typed sizes are still there and follow the same limits.
- **Editing one bin:** select a bin and all of its settings show on the right, still in the drawer. Double-click it, press Enter or use Edit alone to see only that bin, then step to the next one or press Esc to go back. Edits made alone never change another bin, and a size that has no room is refused with the reason.
- **Holder size:** pull the sides of any socket, wrench, collet or cutter holder, or type its width and depth. The rows rearrange to fit. In a drawer, its neighbors stay put, and Fit width makes it as wide as the space or the printer allows and only as deep as the tools need.
- **Scaling sockets and wrenches:** change the first or last size, or type a measurement for the first and last tool, and the sizes between follow. Sizes added this way take the maker's numbers where there are some, and are marked as scaled or estimated where there are none.
- **More of one size:** sockets, wrenches and collets can have a quantity, like cutters.
- **Cutters:** spot drills, reamers and taps. Taps go by thread, such as M6, M10x1.25, 1/4-20 or #10-32. Holders that stand cutters up can have drain holes, and labels can show the length.
- **Wrenches:** combination, open-end and box-end sets, a rail length, and labels on both rails.
- **Collets:** how deep they sit, magnets, drain holes and a title.
- **Bins:** join compartments by clicking a small map, and cut text into the front wall.
- **Fit max:** fills a cutter holder with as many of one diameter as go in it, without changing its size. Type a diameter and length, or pick a group in the list. Other groups keep their places and quantities. It counts straight rows, as the holder is printed.
- **Gridfinity feet:** bins and tool holders both start with feet. The Bottom view (4) shows them. Base > Underside switches a design to a flat bottom.
- **Bins to the wall on the grid:** a bin or rack on a baseplate can reach past the last cell to the drawer wall. Its feet stay on whole cells. Drag a side or a whole bin to the wall, or use Stretch to the walls for everything at once.
- **Moving bins:** drop a bin on others and they shrink, grow, trade places or move to open space. If nothing works, it turns red and stays where it was. Resize neighbors too turns this off.
- **Sizes in the 3D view:** click a width, depth or height to type a new one, for the drawer, a selected bin, or the bin on the Bin tab. Handles on the same things drag them to size, height included. Bins that touch a wall follow it when the drawer changes size.
- **Bins of any size:** a drawer can use the Gridfinity grid, or no baseplate at all. Without one, flat bins of any size fill the drawer wall to wall, 0.5 mm apart.
- **Baseplates:** Gridfinity plates sized to the drawer, extended to the walls, and cut into pieces that fit the printer.
- **Drawer files:** a zip of 3MF or STL files with a parts list, or one STEP file with every part in place. The parts list gives the filament change height.
- **Labels on top:** new organizers put raised numbers on the highest surface as a second color. The app gives the height for the one filament change.
- **Edges:** square, chamfer or fillet, with a size.
- **Leaned wrenches:** lean none, all or only the large ones back off vertical, to fit a shallower drawer. Set the angle up to 65 degrees, or enter a height and the app finds the smallest lean that fits.
- **Collet labels:** each pocket shows its grip size. There are 16 collet sets, ER8 to ER50 in metric and inch, taken from the Techniks catalog. That made 30 sets.
- **End mills and drills:** a Cutters tab with three ways to keep them. Lying in a tray, each in its own lane with a trough at the front, so pressing the front end lifts the other end. In their plastic cases, laid out the same way. Standing up in a block of holes, in one or more rows. A tray can carry a title. Drills can be named by fraction, number (#7), letter (F) or mm.
- **Cutter groups:** a holder is a list of groups, each with a quantity, diameter, length and shank, such as 10 end mills 1/2 in by 3 in. Each group can have its own row, with a limit on how many go in one row, or groups can share rows. A size is printed once per group or at every cutter. Two groups of one size in different lengths get labels such as 1/2 x 3 and 1/2 x 4. Inch and mm sizes can mix in one holder.
- **Several drawers:** a project can hold any number of drawers, shown as a strip of small top views like the plates in a slicer. Drawers can be started, named, copied and deleted. Every design tab has a button that adds to a chosen drawer or to a new one, and an organizer can be moved from one drawer to another. 3MF and STL can export the open drawer or all of them, with a folder for each.
- **Cutter sizes:** 10 new sets with 213 cutters, from the Millstar, Boss Hog, Irwin and Tenyu Tool tables. The tool data now holds 638 tools in 40 sets.
- **Rim color:** any bin or rack can print its top edge in another color, set by a swatch or any custom color, to any depth. The 3MF carries the color. STEP keeps the rim as its own solid. STL can't hold color, so the app and the drawer parts list give the height for the filament change.

## Checks

| Check | Result |
|---|---|
| Rust tests | 43 pass, including random side drags and moves that must never overlap or leave the drawer |
| Random designs, last batch | 109 built in both engines, with the new holder sizes, quantities, cutter kinds, joined compartments and front text among them, 0 faults, typical 3.7 seconds, slowest 26 seconds with every check running at once |
| Random drawers, last batch | 147 drawers, 2,246 organizers, 1,205 bin resizes, 246 holder resizes, 1,047 moves, 38 drawer size changes, 0 faults |
| Fit max | 665 random holders filled, each compared with the next 40 quantities: none could take more, and none grew. Usually 8 ms, 0.3 seconds at most |
| Tipping cutters up | All 213 cutters, lying and in cases, at 4 depth and edge settings: 1,704 tip-ups, none touch the tray |
| FreeCAD | 16 sample designs opened as valid solids, among them five cutter organizers and two bins with colored rims. An earlier round checked a grid drawer and an any-size drawer |

Earlier runs found faults that are now fixed. The latest were a holder pulled onto a second neighbor, holders that shifted or changed rows when the grid was turned off, a bin that got too small to build on a smaller grid, and a height that counted labels left off for lack of room. Before those came a rounded edge that touched the cutter in shallow lanes. Before that came a move that left wrenches hanging over a neighbor, a bin that followed a drawer wall onto another bin, and a rack that traded places onto the wall instead of the grid.

## Leaned wrench example

Wright combination wrenches, 8 to 19 mm, no grid feet. Every version is 255.3 mm front to back.

| Setting | Height, with tools | Rack width |
|---|---|---|
| Upright | 42.4 mm | 186.5 mm |
| Large ones (14 to 19) at 45 degrees | 37.4 mm | 222.7 mm |
| All at 45 degrees | 37.4 mm | 234.1 mm |
| Large ones at 60 degrees | 30.7 mm | 270.5 mm |

Leaning saves height but needs width. Small angles save little: 30 degrees saves only 0.6 mm. The 60 degree rack is too wide for a 256 mm printer. The app warns but does not split a rack into pieces.

## Limits

- Socket rows at different heights need one filament change per row. A step of 0 needs one.
- On bins with a stacking lip, the labels sit below the rim, so the label color change is not the last thing printed. A plain rim fixes that.
- Edge finishes do not apply to finger cutouts or the stacking lip, which must keep its standard shape.
- Box-end diameters and shank widths are still estimates, and they set the spacing between wrenches.
- The part of a bin that reaches past the grid has no feet under it, so it needs print supports there.
- On the grid, a typed size goes to the nearest cell or wall. A plate kept small on purpose, with more than one cell of space beside it, leaves that space for flat trays.
- A holder can't get smaller than its tools need. Moving bins around never resizes a holder. Only its own handles, sizes and Fit width do.
- Tap shanks, and the ends of open-end and box-end wrenches, are estimates and marked that way. Measure them before printing.
- If flat bins already stand on a baseplate, which the app warns about, pulling one with Resize neighbors on can bring a neighbor onto the plate too.
- Bins are rectangles. Bins placed off the grid have flat bottoms and only the drawer walls and their neighbors hold them in place.
- Switching a drawer back to the grid rounds bins to whole cells. Undo brings the old sizes back.
- No maker publishes the size of its plastic cutter cases, so those sizes are estimates and marked that way. Measure one case of each width before printing.
- A colored rim and 2-color labels each need a filament change. Raised labels take the rim's color and need no change of their own.
- Rarely, making a drawer bigger leaves a bin or wrench rack at a wall that no longer fits its place. The app points it out. This showed up in 3 of about 470 random drawers.
- STEP exports only the open drawer. A tray with many groups can be longer than the printer. The app warns, but does not cut a tray into pieces.
- One holder takes up to 200 cutters.
- Obstructions inside a drawer and joints between plate pieces are not built.
- Nothing has been test-printed. SolidWorks, Fusion, ToolCrib CAD, Mac and Linux have not been tried.
