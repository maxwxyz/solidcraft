## 5112039836 assets/locales/pending/14145-kept-measurement-parameters.json:1



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Maintainability & Code Quality** · **Low value**

**Add attribution rows for the new locale files.**

This file and `44972-measure-show-value.json`, `44982-keep-properties.json`, and `kept-callouts.json` have no attribution rows. Add rows under `attribution/pending/`. The asset check excludes pending locale files, but the coding guidelines require “an exact `ATTRIBUTION.md` row for every non-Markdown asset.”





## 5112039845 crates/doc/src/component_properties.rs:503



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/neutral-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Trivial** · **Maintainability & Code Quality** · **Low value**

**Move the new centre-of-volume calculation into an open maths crate.**

Line 503 adds a coordinate-weighted sum. Line 581 divides that sum by the total volume. This is new geometry computation, not just relocation of the existing mass calculation. Keep document selection and material handling here, but delegate the weighted-centre calculation to `cad-geom` so every client can use one implementation.

As per path instructions, SolidCraft “holds state, selection, commands, settings, history and UI, and computes no geometry.”





## 5112039857 crates/doc/src/expr.rs:970



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Preserve the number boundary when renaming dotted references.**

If a kept centre named `Balance` becomes `e3`, this branch rewrites `2Balance.x` as `2e3.x`. The lexer reads `2e3` as a number and then rejects `.x`. Dependent expressions therefore stop evaluating after a valid rename.

An isolated probe of `rename_where` produced `2e3.x` for this case. The scalar control correctly produced `2 e3`. Apply the existing `after_number` and `joins_number` guard to whole-name replacements too.





## 5112039863 crates/doc/src/measured_at.rs:103



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Major** · **Data Integrity & Integration** · **Quick win**

**Kept parameters can ignore body offsets that the shown measurement applies.**

A kept measurement that is a parameter is measured in the step scene. That scene sets `world` to the raw `own` state, so it does not apply each body's offset (crates/doc/src/measured_at.rs:101-104). The shown measurement applies the offset (crates/doc/src/eval.rs:48782-48783, crates/doc/src/eval.rs:48824-48829). Import records a non-identity offset per body inside its component (crates/engine/src/cmd/file_import.rs:1261-1266).

When a component holds two bodies, and at least one has a non-identity offset, a value between them can differ between `measurement.list` and the parameter. Later History steps read the parameter, so they receive the raw value without an error.

The step-mode `axis_of` already applies `model_body_offset` (crates/doc/src/measured_at.rs:143). The measured value and the axis therefore use different frames.

Step-mode measurement must apply each body's own offset and still exclude the component's placement. Add a test with two bodies in one component, where one body has a non-identity offset. The test should compare the parameter with `measurement.list` at the same state.





## 5112039868 crates/doc/src/measurements.rs:269



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Data Integrity & Integration** · **Quick win**

**Invalidate these measurements when a body is excluded from mass.**

`surface_area`, `center_of_volume` and multi-body `volume` of bodies also depend on `massless_bodies`, because they go through `measure_bodies`. `weighs()` returns false for them, so no weight snapshot is stored and the cached number survives the exclusion.



## 5112039875 crates/doc/src/measurements.rs:351



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Major** · **Data Integrity & Integration** · **Quick win**

**Include effective occurrence suppression in the cache snapshot.**

Comparing `occurrences` does not detect configuration suppression. Activating a suppression-only row changes `configs.suppressed_occurrences`, but leaves the occurrence records unchanged (`crates/doc/src/config.rs:552-560`). Component measurements can therefore retain the previous configuration’s totals.



## 5112039884 crates/doc/src/params.rs:3017



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Data Integrity & Integration** · **Quick win**

**Check every renamed part for unread feature inputs.**

If a preserved newer-format input references `Balance.y`, renaming `Balance` bypasses the guard at Lines 3011–3014. That guard checks only `Balance`, while `unread_input_feature` matches complete references (`crates/doc/src/params.rs:2956-2967`).

The rename changes the measurement’s parts, but saving restores the unread input unchanged (`crates/doc/src/newer_file.rs:365-375`). The saved input then references a name that no longer exists.

Run the unread-input check for every old name in `pairs`, including sibling parts when the caller renames one coordinate.





## 5112039891 crates/doc/src/text_params.rs:431



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Allow coordinate names through the text parser first.**

For a kept centre named `Balance`, `'X ' + Balance.x` does not become a built text. `terms` rejects `Balance.x` at `crates/doc/src/text_params.rs:224-225`, because `parameter_path` excludes `.x` and `.y` (`crates/doc/src/expr.rs:1172-1173`). Thus `is_built` returns false before this new check can accept the measurement.

`set_text_param` stores the expression as literal text. The equivalent `.z` expression works.

Let the text parser accept measurement-coordinate syntax, while retaining the namespace-name restrictions.





## 5112039896 crates/engine/src/cmd/component_extract.rs:2232



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Data Integrity & Integration** · **Quick win**

**Preserve component-level measurements during replacement.**

Keep a mass measurement of component A, then replace A with an identical linked component. `standing_for_link` omits the component pick because its lookup accepts only bodies, faces, and edges (crates/engine/src/cmd/measurements.rs:161-167, crates/doc/src/measured_at.rs:307-314).

Replacement changes the occurrence’s component and deletes A. The unchanged measurement then reports that its component was replaced (crates/doc/src/measured_at.rs:295-296). The user must pick it again. Remap component picks as well as body picks. Extracting A alone retains its ID and does not trigger this particular failure.





## 5112039903 crates/engine/src/cmd/component_move_features.rs:357



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Major** · **Data Integrity & Integration** · **Quick win**

**Reframe fixed inertia references when the measured body changes component.**

`all_items_mut()` includes a picked reference edge or face, but not the fixed `MeasuredAbout.at` and `along`. Those are stored in the first measured item's frame. This loop changes that item's component without converting them, so the reported inertia changes although the body stays in place.



## 5112039913 crates/engine/src/cmd/measure_sel/drawing.rs:319



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/neutral-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Trivial** · **Maintainability & Code Quality** · **Low value**

**Move the model-space reach calculation into the shared maths layer.**

Line 319 computes a distance between model points inside the engine. Move this calculation into `cad_geom::reading_marks`; keep the finite-versus-unbounded choice here. This keeps the drawing geometry in the shared implementation.

As per path instructions, “SolidCraft is a consumer of solidcore” and “computes no geometry”; the instruction explicitly includes distance calculations.





## 5112039921 crates/engine/src/cmd/measured_mass.rs:36



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Data Integrity & Integration** · **Quick win**

**Check the construction feature’s type before storing the reference.**

If `about.point` names a construction axis in the measured component, this check accepts it and stores `construction_point`. `construction_feature` searches points, axes, and planes (`crates/engine/src/cmd/construct.rs:448-456`).

The consumer then calculates one axis moment, while `parts()` declares six tensor components (`crates/doc/src/measured_mass.rs:193-198`, `crates/doc/src/measurements.rs:242-244`). The command accepts the measurement, and parameter evaluation can expose that axis moment as the `.xx` tensor component.

Require `ConstructionPoint` for `construction_point` and `ConstructionAxis` for `construction_axis`. Reject mismatches before creating the measurement.





## 5112039928 crates/engine/src/cmd/measurements.rs:422



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Do not silently return a later step when the search budget expires.**

Keep the distance between a bar’s end faces after more than 64 successive hole operations that preserve those faces. Each operation changes the body key, but the distance remains unchanged. This loop stops before reaching the bar’s creation and returns a later `after` step.

That contradicts the earliest-step contract and prevents valid intervening features from using the measurement. Continue to the earliest valid step, or report that the search could not establish it instead of presenting the partial result as final.





## 5112039936 crates/engine/src/cmd/measurements.rs:425



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Include construction references in the step-skip check.**

The selected bodies can remain unchanged while an inertia’s construction axis becomes available. The current skip can pass over the earliest valid step and leave the parameter attached to the final step.



## 5112039943 crates/ui-egui/src/toolbar.rs:4173



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Escape during a callout press closes Measure, and the later move is still saved.**

The Escape handler checks only drags that have already started. A callout press that has not crossed egui's drag threshold is not cancelled. Escape then closes Measure, and the callout stays grabbed. A later move and release saves the new position. The handler comment says the callout owns the press through button-up, so Escape should be consumed in this case too. Make Escape cancel a pressed callout before the pointer moves, as it already does after the drag starts. Measure should stay open, and the release should not save a move.



## 5112039950 docs/book/src/guide/features.md:134



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**State which kept values cannot drive expressions.**

If a component contains placed components, its kept centers and inertia values cannot be parameters (`crates/doc/src/measured_mass.rs:38-45`). The current text promises that a kept value can be used in a later expression. State this limitation and point readers to the reason shown in the measurement row.





