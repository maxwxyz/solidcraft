# Paste New refuses a component with a rib that runs in its sketch plane

**What happens**

A component that holds a plate and an ordinary rib (Direction: in the sketch plane) cannot be copied with Paste New. The command stops with one of these messages, and nothing is copied:

- Rib joined to the plate: `copy geometry differs for body Base`
- Rib as a body of its own: `copied feature failed: the wall along l1 lies entirely inside the part after trimming to Body1`

**What should happen**

The copy appears with its own rib, as it does for a rib that runs along the sketch normal or in a custom direction.

**Steps**

1. Create a component. In it, make a box of 40 x 40 x 5 mm named `Base`, from Z = -5 to Z = 0.
2. Draw a sketch on a plane 10 mm above XY with one line from (10, 10) to (30, 10).
3. Rib: pick the line, thickness 2 mm, depth 20 mm, direction in the sketch plane, joined.
4. Copy the component and choose Paste New, moved by 100 mm along Y.

The same happens with the direction flipped. With a depth of 5 mm and New Body the second message appears, also when the copy is not moved.

**What was tried**

| Rib | Paste New |
|---|---|
| In the sketch plane, joined, depth 20 mm | refused |
| The same, flipped | refused |
| In the sketch plane, new body, depth 5 mm | refused |
| Along the sketch normal, joined, up to the plate | copied |
| Along the sketch normal, joined, depth 10 mm | copied |
| Along the sketch normal, new body, depth 5 mm | copied |
| Custom direction, joined, up to the plate | copied |

**Where to look**

Not proven: the second message names the original's body `Body1` as the one the copy's wall is trimmed to. So the copied rib seems to be trimmed against the original while both still stand in the same place. The message comes from `crates/doc/src/eval_more.rs`, the comparison from `crates/engine/src/cmd/component_clone.rs`.

**Version**

Found with engine calls on the branch of pull request 44357 (`611baf8636` with the corrections on top), which holds `main` of 30 December 2026. The pull request does not change this kind of rib. Not checked in the last release.
