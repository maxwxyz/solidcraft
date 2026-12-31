# Bot-Hinweise zu 44625, Kopf c38235d4bb5ba3ef6422b1486b36904985d887a1

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5105685977 crates/doc/src/annotations.rs:781

** Minor** · **Functional Correctness** · **Heavy lift**

**Resolve grouped rim leaders through the current placement.**

Add Position and Roundness frames to the same rim of a movable component. After an occurrence move, the Roundness leader follows the rim through `edge_along`. The Position leader remains at its original design-space point because conversion samples the edge once (`crates/doc/src/annotations.rs:846`), and this branch always returns that saved point.

The UI uses this point directly (`crates/ui-egui/src/model_annotations.rs:162-170`, `crates/ui-egui/src/model_annotations.rs:233`). The Position frame can therefore point away from its hole while its status remains `ok`.

Keep the anchor relative to the member or body and resolve its current placement. Use the saved world point as a fallback when the target is lost.

## 5105685982 crates/doc/src/annotations.rs:834

** Minor** · **Functional Correctness** · **Quick win**

**Keep the surface group when its saved name resolves to several faces.**

Create Position on a single-face hole, then split its wall without opening the hole. The axis still reads `ok`. If the user changes the frame to Cylindricity, this branch converts its one saved name to `ModelControls::Face`. That name now resolves to several wall pieces, so inspection immediately reports `lost` (`crates/doc/src/annotations.rs:769-774`). The edit succeeds despite losing the valid target.

Collapse the group to `Face` only when `finds_one` succeeds. Otherwise, retain `GroupOf::Surface`, whose whole-wall resolution supports this case.

## 5105685985 crates/engine/src/cmd/annotation_rules.rs:197

** Minor** · **Functional Correctness** · **Quick win**

**Position on a split hole wall can miss a self-datum finding.**

When a hole wall has several faces, the Position axis carries the identity of the feature's first wall face. A datum picked on another face of the same wall keeps its own face identity. `Element::is` compares these identities exactly, so the two do not match. `annotation.choices` and `annotation.check` can then report `self_datum` as satisfied for a frame that uses its own hole as a datum.

The check must treat a datum on any face of the hole's wall as the hole's axis. The PR treats a multi-face wall as one hole, so both picks should produce the same `self_datum` result. Add a case with datum A on a non-first wall face, and confirm that it reports `self_datum`.


Step by step




1. A Position frame uses the axis of a hole whose wall is split into several faces. (crates/engine/src/cmd/annotation_rules.rs:428-431)
2. The axis identity is the feature's first wall face. (crates/doc/src/drawing/dimension.rs:2441-2444)
3. Datum A is picked on a different wall face. Its identity is that face's own index. (crates/doc/src/drawing/dimension.rs:1874)
4. **`Element::is` compares the axis and the datum face with `wall == part`, so the indexes differ and the result is false.** (crates/engine/src/cmd/annotation_rules.rs:197)
5. `datum_is_another` finds no own datum and returns `Fits`. (crates/engine/src/cmd/annotation_rules.rs:318-324)

**Expected** — The same hole wall is rejected as its own datum, whichever face is picked.

**From code** — Only the first wall face matches the axis. A datum on another piece passes silently.

## 5105685989 crates/engine/src/cmd/component_clone_annotations_tests.rs:237

** Minor** · **Functional Correctness** · **Quick win**

**Check the exact translated leader point.**

This assertion checks a sphere, not the preserved pick location. For `z = 4`, both the expected point `(23, 75, 4)` and the incorrect point `(20, 75, 7)` pass. Group status does not validate the leader point, so the other assertions do not reject this result.

Compare each coordinate against the original leader point translated by `[0, 60, 0]`. This also removes the new distance calculation. As per path instructions, flag new geometric computation under `crates/**`, including “a distance”; geometric computation belongs in `solidcore/crates/solidcore`.

## 5105685994 crates/engine/src/cmd/component_clone_annotations.rs:249

** Minor** · **Data Integrity & Integration** · **Quick win**

**Release groups after removing copied composite rows.**

A loaded design can contain a composite row on an axis group whose upper row controls a size dimension. Dimensions are not copied, so this call removes the copied lower row after its group was allocated.

The group remains without a record. Later cleanup preserves it because its snapshot already sees the group as unused (`crates/engine/src/cmd/component_clone_annotations.rs:341-345`). These groups persist and consume `MAX_GROUPS` capacity.

Snapshot `copies` after the copied frames are inserted and before this call. Then call `release_groups` with that snapshot.

## 5105686000 crates/io/src/step_pmi.rs:438

** Minor** · **Data Integrity & Integration** · **Quick win**

**Surface-group tolerances can be dropped from STEP export after a wall face is split.**

A surface group stores its member faces by name. After a cut splits one face of that wall, the name can find several pieces. The model still reports the group as `ok` while those pieces form one whole round wall. The STEP export then calls `face_of` on each member face, and `face_of` refuses any name that does not find exactly one face. The tolerance is listed under `not_written` even though the model reports it as valid.

Axis controls on the same member do not have this problem, because `wall_of` collects every piece of the wall. The surface arm can either write every piece that the status accepts, or the status can stop reporting `ok` when a member name finds several faces. The two must agree.


Step by step




1. A multi-face wall gets a surface-type tolerance, such as cylindricity. The frame becomes a surface group. (crates/doc/src/annotations.rs:832-835)
2. A later cut splits one face of that wall. (crates/io/src/step_pmi.rs:97-116)
3. The member name now finds several pieces. (crates/doc/src/drawing/dimension.rs:5013-5022)
4. **The model status stays `ok`, because the pieces still form one whole wall.** (crates/doc/src/drawing/dimension.rs:4073-4076)
5. The STEP export calls `face_of` on the member face, which requires exactly one face and returns an error. (crates/io/src/step_pmi.rs:438, 90-91)
6. The error is recorded in `not_written`. (crates/io/src/step_pmi.rs:516, 543)

**Expected** — The surface tolerance is written on every piece of the wall, or the status reports that it is not written.

**From code** — The status reports `ok`. The export omits the tolerance and lists it under `not_written`.

## 5105686007 crates/ui-egui/src/model_gdt.rs:644

** Minor** · **Functional Correctness** · **Quick win**

**Undo leaves a stale “no longer whole” hint in the open GD&T tool.**

When a frame is opened while its hole is cut open, the tool caches `axis_lost` as true. Undoing the cut makes the hole whole again. The tool keeps the cached value, so the axis hint still says the hole is no longer whole until the frame is opened again. Refresh the saved axis state when the document changes while the tool is open, or compute the hint from the current model each time it is shown. The axis classification is not affected. Only the hint text is wrong.


Step by step




1. A saved position frame sits on a hole. A cut then opens that hole. The user opens the frame's tool while the hole is open. `edit` caches `axis_lost = true`. (crates/ui-egui/src/model_gdt.rs:439-440)
2. The user chooses Undo while the tool is open. `close_editor_for_history` does not match the GD&T tool, so the tool stays open. (crates/ui-egui/src/lib.rs:2720-2721, crates/ui-egui/src/lib.rs:5226-5236)
3. The hole becomes whole again. The cached value is not recomputed, because the refresh runs only after a replacement pick. (crates/ui-egui/src/model_gdt.rs:641-644)
4. **The hint still reports the stale cached state.** Each frame shows `axis_line()`, which reads the cached `axis_lost`. (crates/ui-egui/src/model_gdt.rs:648-651, crates/ui-egui/src/drawing_workspace/gdt.rs:169-171)

**Expected** — The hint matches the hole's current state after Undo.

**From code** — The hint keeps the "no longer whole" text until the frame is reopened.

## 5105686012 docs/drawing-gdt.md:40

** Minor** · **Functional Correctness** · **Quick win**

**Limit the group-sharing claim to axis controls.**

A new cylindricity frame on the same wall keeps a face reference rather than joining the group (`crates/engine/src/cmd/drawing_gdt_tests.rs:5687-5690`). A datum on the wall is also stored separately (`crates/engine/src/cmd/annotation.rs:672-684`). State that Position and Concentricity axis frames share the group, rather than every record on the hole.
