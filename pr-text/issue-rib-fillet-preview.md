Title: Editing a rib or web with a root fillet shows an error instead of the preview

## What happened

A rib or web that joins the part and has a root fillet builds fine. When it is opened with Edit Feature, the window shows an error and no preview:

> a root fillet needs the walls joined to the part: set the operation to Join

The operation is Join already.

## Steps to reproduce

1. Make a box, 40 x 20 x 5 mm.
2. Draw a line from (5, 10) to (35, 10) in a sketch 15 mm above XY.
3. Make a Rib from the line: Direction Normal, Thickness 2 mm, Root fillet 1 mm, Operation Join.
4. Open the rib with Edit Feature.

Expected: the preview shows the wall. Web takes the same path in the code.

## Design or script that shows the problem

```json
{"command": "solid.box", "params": {"length": 40, "width": 20, "height": 5, "corner": [0, 0, 0]}}
{"command": "sketch.create", "params": {"plane": "XY", "offset": 15, "name": "R"}}
{"command": "sketch.line", "params": {"points": [[5, 10], [35, 10]], "ids": ["l1"]}}
{"command": "sketch.finish", "params": {}}
{"command": "solid.rib", "params": {"sketch": "R", "curves": ["l1"], "thickness": 2, "direction": "normal", "fillet": "1 mm"}}
```

## SolidCraft version and OS

0.77.0, Linux, `main` at `175ba31447`.

## Cause

For a feature that joins, the preview builds only the tool, as a body of its own (`as_new_body` in `crates/ui-egui/src/preview.rs`). It keeps the root fillet, which `round_rib_roots` in `crates/doc/src/eval_more.rs` refuses for a body of its own.

## How it was checked

Seen as a failing window test of the rib with the fix taken out. The test stops at the rib, so the web was not seen failing on its own. Whether OK still applies the edit was not checked. The two places named above are the same on `main` at `175ba31447`, by reading the code. It was not tried in the last release.

The branch for #36498 has a fix and a test for it.
