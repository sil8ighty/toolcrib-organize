# Feasibility tests

These back section 5 of the [Phase 1 review](../PHASE-1-REVIEW.md). They are experiments, not product code.

Run them with the Python inside a FreeCAD 1.1 runtime (OpenCASCADE 7.8.1). `BIN` is that runtime's `bin` folder and `OUT` is an existing folder for STEP files.

| Script | Arguments | Tests |
|---|---|---|
| `bin_solids.py` | `BIN OUT` | Bins and a baseplate as solids, STEP round trip, open edges |
| `foam_solids.py` | `BIN OUT boolean arcs 0` or `BIN OUT boolean poly 400` | 20 pockets with fitted arcs, or raw outlines |
| `camera_height.py` | `BIN/Lib/site-packages` | Photo size error by camera height and tool thickness |
| `grid_waste.py` | none, any Python 3 | Drawer floor usable on 42, 21 and 10.5 mm grids |
