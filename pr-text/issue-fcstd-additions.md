# Additions to issues that already exist

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

Each section stands on its own and can be added to the issue it names.

## For #45395 (one step that cannot be rebuilt costs the whole file its history)

The two files below differ in one step only. Each has a body "Case" and, next to it, a "Plain block" made of a single pad.

| File | Steps of "Case" | Result |
|---|---|---|
| [hist_all_ok.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-additions/hist_all_ok.FCStd) | pad, pocket, fillet | both bodies with history, 7 steps |
| [hist_one_thickness.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-additions/hist_one_thickness.FCStd) | pad, pocket, fillet, thickness | two plain solids and three loose sketches |

The message is "the feature history was not rebuilt, so the file's solids were imported instead: Thickness: FreeCAD feature (shell) is not rebuilt yet". "Plain block" has nothing to do with the thickness, but loses its history too.

![hist_one_thickness](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-additions/hist_one_thickness.png)

Cause: `rebuild` in `crates/io/src/native_cad/design.rs` collects the first step it cannot make (line 289) and then gives up on the whole file.

Suggested extra check for the "Test" section: hist_one_thickness opens with an editable "Plain block", and with an editable pad, pocket and fillet in "Case".

## For #4553 (which steps are rebuilt)

One small file per step. The shown shape has the right volume in every file. The Boolean file also brings its tool body in as an extra solid (separate report).

| Step in FreeCAD | Rebuilt | Message |
|---|---|---|
| Pad, Pocket, Fillet, Mirrored | yes | |
| Polar pattern around a reference axis | yes | |
| Clone of a body | yes | |
| Box (Part) | yes | |
| Extrusion of a sketch as a solid (Part) | depends on its name | "Extrude: its sketch was not rebuilt" (separate report) |
| Extrusion as a surface (Part) | not with these names | "Extrude: its sketch was not rebuilt" (same cause) |
| Thickness | no | "Thickness: FreeCAD feature (shell) is not rebuilt yet" |
| Boolean (PartDesign) | no | "Boolean: FreeCAD feature (combine) is not rebuilt yet" |
| Pocket from a face, not a sketch | no | "Pocket: FreeCAD feature (native) is not rebuilt yet" |
| Pad of one region of a sketch | no | "Pad: a profile that is not a sketch is not rebuilt yet" |
| Additive pipe | no | "Pipe: FreeCAD feature (sweep) is not rebuilt yet" |
| Additive loft | no | "Loft: FreeCAD feature (loft) is not rebuilt yet" |
| Hole | no | "Hole: FreeCAD feature (hole) is not rebuilt yet" |
| Draft (tilted faces) | no | "Draft: FreeCAD feature (draft) is not rebuilt yet" |
| Offset (Part) | no | "Offset: FreeCAD feature (offset) is not rebuilt yet" |
| Fuse (Part) | no | "Fusion: FreeCAD feature (combine) is not rebuilt yet" |
| Cut (Part) | no | "Cut: FreeCAD feature (combine) is not rebuilt yet" |
| Fillet on a Part shape | no | "Fillet: no body to act on" |

Two notes on the messages:

- They use internal words that the user does not see in FreeCAD, such as "shell", "combine", "sweep" and "native". "Native" says nothing at all.
- "Fillet: no body to act on" sounds like a broken file. The real reason is that a fillet is only rebuilt inside a PartDesign body (`design.rs:949`).

## For #16160, point 2 (names)

- Bodies are named after the file in all files that lose their history: "pd_cut", "pd_cut (2)" instead of "Plate" and "Second".
- In a building with 34 solids, this gives "bim", "bim (2)" and so on, so no wall can be found by its name.
- Linked copies get an internal id as their name (separate report).

## For #26600 and PR #40279 (hidden shapes)

The PR also corrects hidden links, hidden link arrays and hidden parts. This is worth a line in its text, because users see it at once. Checked with its changes applied to 0.78.0 and built for this check:

| File | FreeCAD shows | 0.78.0 | with the PR |
|---|---|---|---|
| [links.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/links.FCStd): one hidden copy and a hidden array of two | 7 boxes | 10 | 7 |
| [link_one_hidden.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/link_one_hidden.FCStd) | 2 boxes | 3 | 2 |
| [hidden_part_solids.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/hidden_part_solids.FCStd): a hidden part with a body in it | 2 solids | 3 | 2 |

The two link files give the same numbers with "Import with cadmpeg". The colours stay right on the default way in.

![links](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/links.png)

Cause in 0.78.0: each hidden copy is written to the STEP text as an \`INVISIBILITY\` entry on a \`CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM\`. \`invisible_items\` (\`crates/io/src/native_cad/convert/step_route.rs:29\`) and the STEP reader (\`crates/kernel-solidcore/src/step_in/mod.rs:727\` and \`752\`) do not follow this kind of entry to the copy it hides.

What the PR does not cover, each with its own report:

- tool bodies of a PartDesign Boolean,
- the copies of a building's walls in its storeys, with the hidden ones among them,
- hidden objects in files whose history is rebuilt.

Not checked: a shown link array whose source is hidden, and a link with an offset. The PR names both as open.
