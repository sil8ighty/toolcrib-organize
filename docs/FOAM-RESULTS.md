# Foam workspace results

28 December 2026, on the same Windows 11 PC as Stage 0. This is the photo-to-foam part of the plan, in its own **Foam** tab. Everything runs in the browser and photos are not uploaded.

## What it does

- **Photo:** take, choose, drop or paste one. Scale comes from a coin, a sheet of known size such as Letter paper, the foam itself, or any known length. A sheet or the foam also corrects a tilted camera.
- **Outlines:** each tool is found and listed with its size. Paint to add or remove a part, set each tool's thickness, and tick Straight sides for square blocks.
- **Two ways to lay out:** drag tools from a list onto the board, or keep the layout in the photo. With the foam as the scale, each tool is cut where it lies.
- **Board:** length, width, thickness, corner radius, one or two colors. Each pocket has its own depth, room and finger notches. Boxes, circles, slots and text can be added. Outlines can be edited point by point.
- **Warnings:** thin walls, thin floors, edges too close, cutters too big for a corner, and a sheet or foam size that does not match the photo.
- **Files:** DXF with true arcs and a layer for each depth, STEP, STL, 3MF, SVG and a true-size paper test. Prints can be split to fit the printer.

## Checks

| Check | Result |
|---|---|
| Core tests | 65 passed, 0 failed |
| Random foam boards | 240 on the final version, built by both engines and compared with plain arithmetic: 0 faults |
| DXF in FreeCAD | 24 files, mm and inch: sizes, areas and arcs match. Run before the last changes to photo tracing |
| Photos | 24 rendered photos, 90 tools: all found. Results below |
| Browser | Both ways of laying out, painting, line up, undo, saving and reopening with pictures, inches, light theme, phone and tablet width, all six files: no errors |
| Earlier parts | 121 random designs, 170 drawers, 1,704 tip-ups: 0 faults |

### Photo accuracy

Largest error in length or width of any tool, over six versions of each photo. Tool thickness was given.

| Photo | Largest size error | Area error |
|---|---|---|
| Tilted, on Letter paper | 0.45 mm | 0.6 to 1.7% |
| On the foam, foam as scale | 0.51 mm | -0.4 to 1.4% |
| Coin on dark wood | 1.04 mm | 0.2 to 1.3% |
| Coin on a pale bench | 2.43 mm | -3.9 to 2.5% |

These are pictures drawn by a computer with known sizes, shadows, grain and lens blur. **No real photo has been tested yet.**

## Limits

- A coin is small, so a slight error at its edge grows over a long tool. Paper or the foam itself is about twice as accurate or better.
- Bare steel on a pale gray bench is the hardest case. Its outline can come out bumpy where the shadow starts. Use a background of a different color, or paint and edit the outline.
- The camera sees the widest part of a tool. Undercuts and round undersides are not measured.
- Canadian coin sizes come from coin catalogs. US, euro and UK sizes come from the mints and the European Commission.
- Foam has not been cut and nothing has been test-printed.
- Before launch: a patent review of foam layout software, as planned.
