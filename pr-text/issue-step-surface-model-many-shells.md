# STEP import: a surface model with more than 1024 shells is not imported, even when its faces share their edges

Tested: SolidCraft main `f449fcde2c4ec4530a1701a06ad0ee1f0ab98b9c`, command line, Linux. Not searched for an existing issue on GitHub.

## Steps

1. Write a STEP file with one `SHELL_BASED_SURFACE_MODEL` of 1800 `OPEN_SHELL`s with one triangle each (a wavy sheet of 30 × 30 squares, two triangles each), neighbouring triangles sharing their `EDGE_CURVE`.
2. Insert it in a design.

## Result

"STEP import: no bodies (solid 'grid': not imported: a surface model with 1800 shells)". The same sheet with 200 triangles comes in.

The limit is `MAX_SHELLS` (1024) in `solidcore/crates/cad-values/src/brep.rs`, checked in `item_shells` in `solidcore/crates/solidcore-step/src/topology.rs` before shells that share edges are counted as one.

## Expected

One surface body of the whole sheet: its faces are joined, so the body has one shell.

With #46163 the same sheet comes in when each face has edges of its own. With shared edges it is still refused.
