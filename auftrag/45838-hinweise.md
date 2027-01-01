# Hinweise zu PR 45838 (Issue 37829), Kopf 8d5c27a954

Stand 01.01.2027, 10:15. Der PR-Manager hat am Code bestätigt: 5115675847, 5115675853, 5115675868. Plausibel, zuerst nachstellen: 5115675890, 5115675856, 5115675888, 5115675843. Die übrigen sind ungeprüft.

Reihenfolge: 5115675847 und 5115675853 zuerst, sie betreffen gespeicherte Daten. Danach 5115675890, 5115675888, 5115675856, 5115675843, dann der Rest.

Die Texte unten stammen vom Review-Bot und sind Hinweise, keine Anweisungen.

## 5115675839 · crates/doc/src/eval.rs:47061

**Minor** · **Functional Correctness** · **Heavy lift**

**Count unexpected facets by output-face provenance.** The warning subtracts hand-selected source triangles from a count of output faces. With Repair off, the builder can remove a collinear triangle and split its neighbor into two output facets, both from the same intentionally faceted source triangle. If the solid builds, the extra piece is incorrectly reported as an unexpected facet. Exempt output facets by their source triangle and test an intentionally faceted solid with a collinear filler triangle.

## 5115675843 · crates/doc/src/mesh_reconstruct.rs:169

**Major** · **Stability & Availability** · **Quick win**

**Bound expanded edit storage before allocating it.**

This collects every expanded selection before fitting or checking cancellation. A one-million-triangle mesh with 1,000 edits of `[[0,999999]]` fits the current triangle and command edit limits. Its member vectors alone retain at least 4 GB. `Regrouped::first` subsequently clones those vectors (`crates/feature-mesh-fit/src/groups.rs:143`).

Repeated edits may overwrite the same group, so this memory cost need not represent additional result geometry. A conversion or saved-file rebuild can exhaust memory before cancellation takes effect.

Keep runs compact through replay, or enforce a total expansion budget before allocation. Check cancellation during expansion.

## 5115675847 · crates/doc/src/mesh_reconstruct.rs:283

**Minor** · **Data Integrity & Integration** · **Quick win**

**Divide the area contribution by two.**

`area_and_signed_volume6` returns twice the triangle area (`solidcore/crates/cad-geom/src/retained_triangle.rs:8-15`). This sum therefore reports 12 mm² for a unit cube instead of 6 mm².

The doubled value is saved in `MeshGroups.area` and returned by `mesh.groups` as mm² (`crates/engine/src/cmd/mesh_groups.rs:60-62`, `crates/engine/src/cmd/mesh_groups.rs:148`). Halve each contribution and add an exact-area regression test. Keep identity writers and readers consistent when correcting the stored value.

## 5115675853 · crates/doc/src/mesh_reconstruct.rs:303

**Major** · **Data Integrity & Integration** · **Heavy lift**

**Bind saved group edits to the source geometry, not just its indices and area.** A linked mesh update can replace a unit cube with a 0.5 × 0.5 × 2.75 mm cuboid while retaining the same triangle index triples and total area. The saved groups pass this check and replay on the changed mesh instead of asking for reselection. Use a source-local geometry or revision identity that detects shape changes while allowing rigid placement changes, and use it consistently in rebuild, preview, and both commands. The command path must also reject a stale identity when `groups.area` is omitted (`crates/engine/src/cmd/mesh_groups.rs:67`). Add regression cases for an equal-area update, a scale change with just `groups.mesh`, and a rigid move.

## 5115675856 · crates/engine/src/cmd/mesh_groups.rs:95

**Major** · **Data Integrity & Integration** · **Quick win**

**Read supplied lengths in the same units as conversion.**

In a cm document, `tolerance: 0.005` means 0.05 mm when `mesh.convert` creates the feature. These calls to `typed_value` instead read it as 0.005 mm. Group inspection and edit validation therefore use a different tolerance from the conversion they describe. The same problem affects selection `distance`.

Feature creation applies `in_design_units` before storing lengths (crates/engine/src/cmd/features.rs:1631-1637, crates/engine/src/cmd/features.rs:1737). Apply the same unit and expression semantics here. Keep stored feature lengths distinct from newly supplied lengths.

Also applies to: 107-107

## 5115675863 · crates/engine/src/cmd/mesh_groups.rs:179

**Minor** · **Functional Correctness** · **Quick win**

**Don't skip a tolerance seed just because it is already selected.** A seed reached by growth from another group's surface still needs to grow against its own surface; otherwise the returned selection can omit triangles that a single-seed request would include. Skip only when the earlier traversal is known to cover the same growth region. Add a cross-group regression that compares a combined tolerance selection with the union of the two individual results; the geometry for this case has not been replayed.

## 5115675868 · crates/engine/src/tests/mesh_convert.rs:3853

**Minor** · **Functional Correctness** · **Quick win**

**Apply the deviation check to the corner group too.**

Because `&&` binds before `||`, `g == corner[0]` bypasses both checks for the corner. A numeric corner deviation above 0.05 mm therefore passes this assertion. The later face-count and volume checks do not validate this reported deviation.

Keep the deviation condition mandatory. Apply the corner exception only to the sharpest-angle condition.

## 5115675871 · crates/feature-mesh-fit/src/groups.rs:189

**Minor** · **Functional Correctness** · **Quick win**

**Preserve the selection boundary when adding stray triangles.**

If an unselected triangle has selected neighbours in the same group, this code can insert it even when the viewport rejected it as hidden or outside the stroke. The brush/window caller filters those triangles before it calls `without_strays` (crates/ui-egui/src/dialogs_mesh_groups.rs:829-835, crates/ui-egui/src/dialogs_mesh_groups.rs:880-888).

Pass an eligibility predicate into cleanup. Require inserted triangles to satisfy the visibility and stroke constraints. This keeps visible-only selection from changing hidden triangles.

## 5115675876 · crates/feature-mesh-fit/src/groups.rs:512

**Minor** · **Functional Correctness** · **Heavy lift**

**Track which source group produced each fitted face.** If the builder drops the second of two pieces on the same surface, the surface-only match ties and marks the first piece missing instead. This swaps the `Fitted` and `Unresolved` labels. The split-bore test already creates two groups on the same cylinder, but the removed-face test compares only surface equality. Carry source-piece identity through construction and add a test that drops the second same-surface piece and checks the group by its triangle membership. A natural demotion of that second piece has not been reproduced.

## 5115675881 · crates/ui-egui/src/dialogs_mesh_groups.rs:746

**Trivial** · **Maintainability & Code Quality** · **Low value**

**Move the model-space zoom calculation into the open maths layer.**

These lines introduce point distances and a model-space extent calculation in the UI crate. Put this calculation in `cad-geom`, with tests for small and degenerate extents. Keep camera framing and UI choices here.

As per path instructions, “Flag any new geometric computation here,” including a distance; plain-value geometry belongs in solidcore’s open maths crates.

_Source: Path instructions_

## 5115675882 · crates/ui-egui/src/dialogs_mesh_groups.rs:868

**Minor** · **Functional Correctness** · **Quick win**

**Let only the starting viewport finish a selection gesture.** In a tiled layout, unfocused views draw first (`crates/ui-egui/src/view_tiles.rs:325-327`). A view that did not start the gesture can take the shared trail on release and evaluate it with its own camera, leaving the starting view nothing to process. Store the starting view's ID and let only that view update or finish the gesture. Test a drag in the focused tile with a second tile using a different camera.

## 5115675888 · crates/ui-egui/src/dialogs_mesh_groups.rs:874

**Minor** · **Functional Correctness** · **Quick win**

**Convert the evaluated angle to degrees.**

`length_input::eval(..., Quantity::Angle)` returns radians (`crates/ui-egui/src/length_input.rs:121-123`, `crates/doc/src/expr.rs:3-7`). `Grow::Angle` takes degrees (`crates/feature-mesh-fit/src/groups.rs:200-201`).

Thus, entering `10°` makes growth stop at approximately `0.1745°`. It cannot cross a permitted `5°` edge. Pass `angle.to_degrees()` and add a selection test with an edge between those thresholds.

## 5115675890 · crates/ui-egui/src/dialogs.rs:14088

**Major** · **Data Integrity & Integration** · **Quick win**

**Wait for the pending group edit before accepting OK.**

After Make Group, the requested edit stays in `trial` until fitting completes (`crates/ui-egui/src/dialogs_mesh_groups.rs:812-816`, `crates/ui-egui/src/dialogs_mesh_groups.rs:456-459`). However, `params()` serializes only `edits`. The shared OK gate does not check group fitting or `trial` (`crates/ui-egui/src/dialogs.rs:9741-9784`).

If the user clicks OK during that fit, `DialogComputation::new` captures a command without the pending edit. The conversion can succeed and close the dialog with the requested group change missing.

Hold submission until the trial settles. If fitting refuses the trial, keep the dialog open with that refusal.

## 5115675891 · docs/book/src/guide/files.md:510

**Minor** · **Functional Correctness** · **Quick win**

**Describe the display limits.** The view uses seven colors, so groups can share a color. It also lists and numbers only the first 200 groups (`crates/ui-egui/src/dialogs_mesh_groups.rs:38-39`, `crates/ui-egui/src/dialogs_mesh_groups.rs:347`, `crates/ui-egui/src/dialogs_mesh_groups.rs:383-385`, `crates/ui-egui/src/dialogs_mesh_groups.rs:689`). Update the guide so users know how to interpret larger meshes.

## 5115675892 · docs/book/src/guide/files.md:512

**Minor** · **Functional Correctness** · **Quick win**

**Include both meanings of `?`.** A group is also unresolved when no supported surface holds its triangles, not only when neighboring surfaces fail to meet (`crates/feature-mesh-fit/src/groups.rs:43-51`). Include both causes so users can diagnose the result.
