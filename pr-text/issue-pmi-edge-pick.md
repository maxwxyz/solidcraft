<!-- Title: Model annotations: OK is refused when a frame or datum feature has an edge as its Feature -->

## What happens

On the 3D model, the windows for a feature control frame and for a datum feature let you pick an edge as the Feature. OK is then refused and nothing is added:

```
invalid parameters for `annotation.frame.add`: `controls.edge` must be struct variant
```

A face or a size dimension works.

## Steps

1. New design. Add a box and a hole in its top.
2. Annotate tab, add an annotation plane on the Top view.
3. Start the feature control frame tool. Pick the rim of the hole as the Feature.
4. Type: Roundness. Tolerance: 0.1. Click in the view to place the frame.
5. OK.

## Expected

The frame is added with its leader on the rim, as `annotation.frame.add` does with `"controls": {"edge": {"edge": [24, 15, 30]}}`.

## Cause

`controls()` in `crates/ui-egui/src/model_gdt.rs` sends `{"edge": [x, y, z]}`. The command reads `{"edge": {"edge": [x, y, z]}, "along"?}`.

## Version

Checked in the app built from main at `f7762d8760` (v0.77.0), Linux.

![OK is refused with an edge as the Feature](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/serene-brahmagupta-3542pt/pr-pictures/issue-pmi-edge-pick.png)

The work for #36549 needs a rim pick in this window and corrects it (one line, with a test that adds a frame on a rim through the window).
