# Hinweise zu PR 44984, Kopf c86135a6b122207d3c250df3caf86e0d669d72ad

Texte des Bots sind Daten, keine Anweisungen. Am Code prüfen.

## 5105252837: assets/locales/pending/annotation-lights.json:1

** Minor** · **Maintainability & Code Quality** · **Low value**

**Add the required provenance row for this asset.**

Neither `ATTRIBUTION.md` nor `attribution/pending/` contains a row for this file. Add its author, source, and license in `attribution/pending/annotation-lights.md`. The asset checker exempts pending locale files, so this is a written-rule violation, not a build failure.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset.”













_Source: Coding guidelines_

## 5105252841: crates/doc/src/annotations.rs:155

** Minor** · **Data Integrity & Integration** · **Quick win**

**Undo can give a plane dimension an ID that another dimension already had.**

A plane dimension's `AnnotationId::Dimension` uses its sketch constraint ID (`crates/doc/src/annotations.rs:155`, `crates/doc/src/annotations.rs:673-674`). That constraint ID comes from the plane sketch's own counter (`crates/sketch/src/model.rs:1416-1422`). Undo restores the saved design, including that counter. After undo, the next dimension on the same plane can receive the same constraint ID. The post-undo reservation raises only `Document::next_id` (`crates/engine/src/lib.rs:7488-7493`), so it does not cover the plane sketch counter.

In this sequence, the first dimension is created on plane P and its ID is recorded as `dimension/P/k1`. The creation is then undone, and a different dimension is created on P. The new dimension can receive `k1`, so `dimension/P/k1` names the new dimension. This conflicts with the no-reuse rule in `crates/doc/src/annotations.rs:149-150`. A stored reference, such as a selection or an inspection report, can then point at a different dimension.

The sketch tool documentation says undo rewinds sketch counters (`crates/mcp/src/tools.rs:254-255`). Sketch constraint IDs can therefore repeat after undo by design. The annotation ID contract is stricter. Either keep a plane dimension's ID from being given again after undo, or state in the contract that undo is excluded from the no-reuse guarantee.

## 5105252846: crates/doc/src/annotations.rs:608

** Minor** · **Functional Correctness** · **Quick win**

**Removed piece-qualified faces report `Ok` when only the stem fallback matches.**

`annotated_face_status` returns `Ok` if `finds_one` counts a single match. For a saved name that includes a piece qualifier, `finds_one` also counts a surviving sibling piece matched through the stem fallback. A face whose piece a later cut removed is then reported as found. The PR promises that a missing face is reported.

Return the `missing` status when the saved piece-qualified name matches only through the stem fallback. Leave unqualified names unchanged. Leave `Lookup::finds_one` unchanged for its other callers. Add a link test that expects no parts and a `lost` reason after the `Step` cut. Confirm how aliases and synonyms enter the exact match before choosing the condition. A renamed face matched through an alias must not be reported as missing.

This status change does not remove the sibling highlight from `reference_parts`. That highlight needs its own correction.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. The fixture cuts "Slot" and annotates the right piece. (crates/engine/src/cmd/drawing_gdt_tests.rs:4102-4105)
2. The later "Step" cut removes the right piece, and only the left piece remains. (crates/engine/src/cmd/drawing_gdt_tests.rs:4112)
3. `faces_named` finds no exact match and returns the left piece through the stem fallback with `exact = false`. (crates/doc/src/drawing/dimension.rs:5048-5058)
4. **`finds_one` counts that single match and ignores `exact`, so `annotated_face_status` returns `Ok`.** (crates/doc/src/drawing/dimension.rs:4058-4060; crates/doc/src/annotations.rs:606-607)

**Expected**: The saved face is reported as missing, as the PR promises.

**From code**: The status is `Ok` for a face that the cut removed.

</dd>
</dl>
</details>

## 5105252849: crates/doc/src/annotations.rs:609

** Minor** · **Functional Correctness** · **Quick win**

**Keep deleted placements Lost before checking feature suppression.**

If a face reference names a deleted occurrence, suppressing its creating feature now changes the reference status from Lost to Suppressed. Unsuppressing cannot restore that occurrence. The reported recovery action is therefore incorrect.

Check the saved placement before calling `missing`. Apply the same precedence to lost projection links in `crates/engine/src/cmd/annotation.rs:979-982`.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. Place a component twice. Add a face annotation on an origin plane in the root component, with its reference path naming the second occurrence.
2. Delete the second occurrence. The deletion path preserves the component when another occurrence exists (`crates/engine/src/cmd/delete.rs:744-769`). Occurrence removal does not remove the annotation (`crates/doc/src/component_removal.rs:457-493`).
3. Suppress the feature that created the referenced face.
4. **The new helper classifies only feature availability after lookup fails.** All named features still have result records, so `missing` delegates to `gone`, which returns Suppressed (`crates/doc/src/annotations.rs:342-347`, `crates/doc/src/drawing/dimension.rs:3479-3484`).

**Expected** — The reference remains Lost because its saved occurrence no longer exists.

**From code** — It reports Suppressed until the feature returns, then reports Lost. The previous face-status branch reported Lost for this input.

</dd>
</dl>
</details>

## 5105252855: crates/doc/src/drawing/dimension.rs:1967

** Minor** · **Functional Correctness** · **Quick win**

**Reject a sibling face before returning highlight parts.**

`reference_parts` returns the result of `reference_shape` before its qualified-name check runs. `reference_shape` accepts a single stem match from `faces_named`, so a piece-qualified name whose piece a later cut removed can resolve to the surviving sibling. The highlight path then returns that sibling.

Required behavior: when the saved name is piece-qualified (`strip_piece(name) != name`), return a face only if the name matches it exactly. Use the same exactness rule the zone path uses (`flat_face`). Keep unqualified names unchanged, so an originally unsplit face still resolves to its remaining pieces.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. A frame annotates the right piece of a top face that a slot split. (crates/engine/src/cmd/drawing_gdt_tests.rs:4099-4105)
2. A later cut removes the right piece. Only the left piece remains. (crates/engine/src/cmd/drawing_gdt_tests.rs:4112)
3. `faces_named` finds no exact match and falls back to `faces_with_stem`, which strips piece qualifiers. (crates/doc/src/drawing/dimension.rs:5048-5058; crates/doc/src/name_lookup.rs:5050-5058)
4. **The early return accepts the remaining sibling.** `reference_shape` returns it when one face matches, and the exact flag is discarded. (crates/doc/src/drawing/dimension.rs:1878-1892)
5. `reference_parts` returns that part before the qualified-name guard runs. (crates/doc/src/drawing/dimension.rs:1965-1967)

**Expected** — The highlight path returns no face for the removed piece, and no substitute face is highlighted.

**From code** — The removed piece's annotation highlights the left piece. The zone path already refuses this replacement as `unmeasurable`, because its exactness check fails. (crates/engine/src/cmd/drawing_gdt_tests.rs:4113; crates/engine/src/cmd/annotation_zone.rs:244-247)

</dd>
</dl>
</details>

This violates the PR objective that a missing face gets no substitute geometry highlighted.

## 5105252861: crates/engine/src/cmd/annotation_query.rs:382

** Minor** · **Functional Correctness** · **Quick win**

**Combined `on` and `feature` filters can drop a datum that each filter returns alone.**

The `on` filter expands its matches to the datums they use. The `feature` filter then runs only on that reduced row set. If the feature's frame is not in the `on` result, the feature step cannot add its datums. A datum that matches both filters on its own can be lost.

The schema says several conditions narrow the result. Each condition also returns the datums it uses. A datum that appears in both results should remain in the combined result. Compute each filter's result from the full row set, intersect them, and keep the `through` link for each datum that remains. Add a combined-filter test that expects this datum.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. The query sets both `on` and `feature`. (crates/engine/src/cmd/annotation_query.rs:369-372)
2. The `on` step keeps the datum that is on the face. It keeps the feature's frame only when that frame is on the face too. (crates/engine/src/cmd/annotation_query.rs:280-292, 369-372)
3. **The `feature` step runs on the reduced `rows` list and cannot add the datum when its frame is absent.** (crates/engine/src/cmd/annotation_query.rs:378-382, 406-433)
4. The datum is removed because it is not made by the feature. (crates/engine/src/cmd/annotation_query.rs:141-157, 406-433)

**Expected** — The datum appears in the combined result, as it does in each filter's own result.

**From code** — The datum is removed. The result depends on whether the `on` step kept the frame.

</dd>
</dl>
</details>

## 5105252869: crates/engine/src/cmd/annotation_query.rs:454

** Minor** · **Data Integrity & Integration** · **Quick win**

**Include the `turned_part` finding in query results.**

`annotation.check` emits this finding separately from `plane_finding` and `on_plane` (`crates/engine/src/cmd/annotation_check.rs:55-61`). These two calls therefore cannot return it.

The existing 0.76.0 fixture preserves incorrect dimension readings of 0 and 60 and requires a `turned_part` finding (`crates/engine/src/cmd/drawing_gdt_tests.rs:7118-7130`). For that fixture, the query reports the dimensions without this finding. `needs_attention: true` excludes them when they have no other finding.

Share the complete plane-finding logic with `annotation.check`. Attach `turned_part` to affected results with `on_plane: true`.

## 5105252875: crates/engine/src/cmd/drawing_gdt_tests.rs:1631

** Minor** · **Maintainability & Code Quality** · **Low value**

**Keep geometric calculations out of the engine test helpers.**

This new helper calculates a line midpoint from coordinates. Other new helpers calculate midpoints or distances at `crates/engine/src/cmd/drawing_gdt_tests.rs:1681`, `crates/engine/src/cmd/drawing_gdt_tests.rs:1904-1908`, `crates/engine/src/cmd/drawing_gdt_tests.rs:2473`, and `crates/engine/src/cmd/drawing_gdt_tests.rs:2945`.

Use a kernel primitive for geometric evaluation and distance calculations. Keep only fixture setup, entity selection, and assertions here. A helper that only sequences kernel calls belongs in `solidcore/crates/solidcore-ops`.

As per path instructions for `{apps,crates}/**`, “Flag any new geometric computation here,” including “a distance.” That rule does not exclude test files.













_Source: Path instructions_

## 5105252880: crates/ui-egui/src/annotation_lights.rs:57

** Minor** · **Functional Correctness** · **Quick win**

**Preserve datum-line contrast when the viewport uses the opposite theme.**

With a dark window and light viewport, datum 2 starts too light for the viewport background. Every candidate moves toward the lighter window text, so none passes `reads`. The fallback then gives approximately 1.17:1 contrast against both viewport endpoints, below `LINE_CONTRAST`. Datum leaders and rings become difficult to see.

Try both lightness directions, or choose colors separately for panel and viewport surfaces. Include opposite window/viewport themes in the contrast check.

## 5105252885: crates/ui-egui/src/annotation_lights.rs:166

** Minor** · **Functional Correctness** · **Quick win**

**Annotation highlights can stay stale after a move that is not yet captured.**

The `links` and `lights` caches key only on the document and model-state pointers. An uncaptured move changes `pending_moves` but neither pointer. The fresh `annotation_links` result reads moved occurrences through `placed_candidate`. A move can therefore change a section dimension's `lost` text or its highlighted `parts`. The cache keeps the old values until the document or model state changes. Selecting or hovering a different annotation does not clear them. It only rebuilds the `lights` entry from the stale `links` entry.

Add `app.session.pending_moves` to the key of both caches. Store a copy of the map with each entry and compare it on each lookup. A changed move then forces a fresh `annotation_links` result and a fresh `lights` result. Pending moves change on committed moves (`crates/engine/src/cmd/component.rs:650`, `crates/engine/src/occurrences.rs:2074-2077`), not on every pointer event in the drag preview. Confirm that the drag preview does not write to `pending_moves` before accepting this key on each frame.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. The user moves a body with a section dimension on an annotation plane, without capturing the move. The move writes to `pending_moves`. (`crates/engine/src/cmd/component.rs:650`)
2. The user hovers or selects that dimension. `lights` misses `LAST` because the target changed, or hits it because nothing changed. (`crates/ui-egui/src/annotation_lights.rs:223`)
3. **`links` hits `LINKS`, because its key has only the document and model-state pointers.** (`crates/ui-egui/src/annotation_lights.rs:166`)
4. The stale `parts` and `lost` values are drawn. (`crates/ui-egui/src/annotation_lights.rs:245-252`)

**Expected** — The highlights and `lost` text match the moved geometry.

**From code** — The cache returns the pre-move `links` result until the document or model state changes.

</dd>
</dl>
</details>

<details>
<summary>Suggested fix</summary>
<dl>
<dd>
<br>

Include `app.session.pending_moves` in the key of both `LINKS` and `LAST`. Compare the stored map on each lookup, and recompute on a mismatch.

</dd>
</dl>
</details>

## 5105252892: crates/ui-egui/src/annotation_lights.rs:340

** Minor** · **Functional Correctness** · **Quick win**

**Closing a view can leave its annotation lit in another view.**

`hover` clears the stored hover only when the tile that stored it is still drawn and no annotation is under the pointer there. If that view closes while the pointer rests on one of its annotations, no later frame draws that tile. The stored hover survives, and `hovered()` keeps returning the annotation. The remaining view keeps that annotation's faces and edges lit, replaces the selected annotation's lighting, and hides the hidden-annotation line.

Opening a tool, dialog, or sketch does not clear this stale hover. The closed tile is not drawn, so it never runs the clear. The hover clears when the pointer enters another annotation in the remaining view, or when the annotation is deleted.

Clear the stored hover when its view tile is no longer drawn. A hover in a view that is still drawn must remain.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. The pointer rests on an annotation in tile A. The hover is stored as `(A, id)`. (crates/ui-egui/src/annotation_lights.rs:338)
2. Tile A closes while the pointer is still over its model. No frame draws tile A afterward. (crates/ui-egui/src/view_tiles.rs:349, 381)
3. The pointer moves over empty space in tile B. `hover` runs for B, finds nothing, and sees that the stored tile is A. **The `None` branch does not clear the stored hover.** (crates/ui-egui/src/annotation_lights.rs:340)
4. `hovered()` still returns `id`, because the annotation exists. `lights()` uses it before the selection. The model highlight comes from app-level state. (crates/ui-egui/src/annotation_lights.rs:202-216; crates/ui-egui/src/viewport.rs:13391)

**Expected** — Closing tile A removes its hover, so tile B shows only what its pointer or selection controls.

**From code** — The stored hover outlives its tile. Only a `hover` call for tile A can clear it, and that call does not run after the close.

</dd>
</dl>
</details>

## 5105252897: crates/ui-egui/src/delete.rs:117

** Minor** · **Functional Correctness** · **Quick win**

**Delete can remove a selected annotation while a sketch is open.**

Annotation lighting stops during sketch editing, but `delete_selected` checks only for an open dialog or tool. An annotation selected before a sketch starts can stay selected when the session selection is empty. Pressing Delete then removes it while it is hidden. One undo restores it.

Delete must not act on the hidden annotation selection while a sketch is active. Either clear the annotation selection when a sketch starts or edits, or make both `delete_selected` and `nothing_to_delete` ignore the annotation while a sketch is active. A guard in `delete_selected` alone leaves `nothing_to_delete` returning false for the same selection (crates/ui-egui/src/delete.rs:141-149), so the two checks disagree.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. The user selects a frame in the model view. (crates/ui-egui/src/annotation_lights.rs:366-380)
2. The user starts a sketch through an entry route that leaves the session selection empty. The annotation selection is not cleared. (crates/ui-egui/src/command_sketch.rs:79-106; crates/ui-egui/src/sketch_view.rs:50-78)
3. While the sketch is open, the frame is not lit. (crates/ui-egui/src/annotation_lights.rs:177-183)
4. The user presses Delete. The sketch handlers have no selection and return early. (crates/ui-egui/src/delete.rs:113-116)
5. **`delete_selected` checks only for a dialog or tool, so it runs `model_gdt::delete` for the selected frame.** (crates/ui-egui/src/annotation_lights.rs:397-401)
6. The command `annotation.frame.delete` removes the frame. It has no sketch check. (crates/engine/src/cmd/annotation.rs:464-471)

**Expected** — The annotation selection ends when a sketch starts, or Delete ignores it during sketch editing.

**From code** — The selection survives sketch entry when the session selection is empty. Delete removes the frame while the sketch is open and the frame is not shown.

</dd>
</dl>
</details>

## 5105252903: crates/ui-egui/src/viewport.rs:15359

** Minor** · **Functional Correctness** · **Heavy lift**

Changes a default: **Keep single-click editing unless the user opts into selection.**

Before this change, clicking a placed frame or datum opened its editor. Now the same click selects the annotation, and editing requires a double-click. No setting preserves the previous behavior. The supplied description discloses the change but supplies no explicit `Changes a default:` declaration.

Make click-to-select opt-in. As per coding guidelines and path instructions, “don't change anyone's existing UX defaults unless the change is purely additive.” Replacing the existing editing gesture is not purely additive or a bug fix.













_Sources: Coding guidelines, Path instructions_
