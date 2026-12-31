## 5112017805 crates/ui-egui/src/dialogs_assembly.rs:4990



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Use displayed placements on both sides of this marker transform.**

The marker for a picked component or joint origin can be drawn away from the previewed part. This happens when the component has an uncaptured move and the joint preview then moves it.

`pick_frame::attached` returns the displayed position, which includes the pending move `P`. This branch then applies the change from the stored placement `S` to the solved placement `N`. The solver writes `N` to the document and drops the pending move (`crates/engine/src/cmd/joints.rs:792-811`, `crates/engine/src/cmd/joints.rs:893`). The marker therefore lands at `P * S⁻¹ * N` instead of `N`. Only the drawn marker is affected, not the joint parameters.

The body mapping avoids this by comparing `s.placed_document()` with `preview.shown_doc` (`crates/ui-egui/src/dialogs_assembly.rs:4611-4618`). Use the same pair here. `interaction.document` holds `preview.doc`, so `JointInteraction` also needs to keep `shown_doc` for this lookup. Changing only `before` would misplace a part whose pending move survives the preview.





## 5112017812 crates/ui-egui/src/dialogs_move/coordinates.rs:88



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Preserve construction feature IDs when Free Move resolves planes and axes.**

Construction features can share a name. For example, an existing test creates two axes named `Guide` at different positions (`crates/ui-egui/src/sketch_modify_ui_tests.rs:2919-2937`). If the user picks the second one as Free Move's Pivot or Reference, this path can use the first one or fail to resolve the pick.

The pick carries its feature ID, but `pick_frame::reference` sends planes and axes through `snap_in`. The plane and axis branches of `snap_of` ignore `feature`, search by name, and emit a name-only parameter (`crates/ui-egui/src/dialogs_assembly.rs:1657-1712`, `crates/ui-egui/src/dialogs_assembly.rs:1714-1767`). For same-named features in different components, the first match also chooses the component. Before this change, Free Move used `plane_of_pick(.., feature)` and `picked_axis`, which respected the ID.

Resolve `Some(feature)` by ID before falling back to the name. The emitted parameter must also identify that feature, because the engine resolves it again. Alternatively, keep the previous ID-aware lookup here for construction planes and axes. Please add a regression test that picks the second of two same-named features.

Also applies to: 90-90





## 5112017819 crates/ui-egui/src/selection.rs:491



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Keep sketch-circle frames selectable in Align.**

For body Align, enable Match frames and then pick a sketch circle. The field still accepts `CURVES`, but this condition rejects the resulting `Sel::SketchCurve`. Before this change, that pick passed. The shared frame converter still supports it (`crates/ui-egui/src/pick_frame.rs:109`).

Check the curve type where the session is available. Preserve supported circles, arcs, and ellipses while keeping the intended sketch-line rejection. Picking the circle before enabling Match frames currently avoids this rejection.





