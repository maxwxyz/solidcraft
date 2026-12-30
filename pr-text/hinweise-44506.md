# Review findings of 44506, for reading only

## 5099291213 crates/doc/src/eval_surface.rs:4209

** Minor** · **Functional Correctness** · **Quick win**

**Apply the feature’s construction-curve policy to the handle query.**

For an XY sketch revolved about Y, select an ordinary line `(10,0) → (10,10)` and a connected construction line `(10,10) → (-20,10)`. With `omit_construction: true`, evaluation revolves only the ordinary line (`crates/doc/src/eval_surface.rs:1310`). This helper retains both lines. The kernel then uses the construction line’s farthest endpoint to choose the opposite rotation axis (`solidcore/crates/cad-geom/src/strip_frame.rs:110-120`).

The handle consequently turns opposite to the generated surface. Pass the feature’s omission policy into this helper and filter the curves before constructing the chains.

## 5099291221 crates/doc/src/eval_surface.rs:4211

** Minor** · **Maintainability & Code Quality** · **Quick win**

**Move the axis projection out of the document layer.**

This line computes a direction from projected coordinates inside `crates/doc`. Move the world-to-sketch axis conversion into an open-maths helper, or extend the solidcore primitive through the kernel interface. Keep this function responsible for selecting inputs and sequencing calls.

As per path instructions, “SolidCraft is a consumer of solidcore” and “computes no geometry.”

_Source: Path instructions_

## 5099291233 crates/doc/src/eval_surface.rs:4223

** Minor** · **Functional Correctness** · **Quick win**

**Preserve construction-curve inclusion when editing a tapered surface extrude.**

A valid surface extrude can use a closed loop of construction curves with `omit_construction: false`. Edit Feature restores those curve IDs (`crates/ui-egui/src/dialogs_surface.rs:2717-2718`), and evaluation respects the feature’s flag (`crates/doc/src/eval_surface.rs:1229`). This helper instead removes every curve because it always passes `true`.

The helper returns an empty-selection error, which the handle caller converts to `None` (`crates/ui-egui/src/canvas/surface_handles.rs:277-279`). The valid feature therefore has no taper handle. Accept and propagate the edited feature’s omission policy instead of hardcoding it.

## 5099291244 crates/kernel-solidcore/src/offset_curve.rs:109

** Minor** · **Functional Correctness** · **Quick win**

**Do not use the body size as the offset distance for side selection.**

On a rectangular face measuring `1000 × 0.1`, a `0.01` offset from a long boundary edge fits. The construction probes `0.005` into the face. This query instead passes `size`, so `sources` probes approximately `1` in both directions (`crates/kernel-solidcore/src/offset_curve.rs:159`).

Both probes miss the narrow face. `edge_side` then returns an error, and the UI removes the handle through `.ok()?` (`crates/ui-egui/src/canvas/surface_handles.rs:96`). Typing the distance still works.

Pass the requested distance through the query and its UI cache key (`Ask`), or determine the inward side without this oversized probe.

## 5099291256 crates/ui-egui/src/canvas/surface_handles.rs:190

** Trivial** · **Maintainability & Code Quality** · **Quick win**

**Move the new model-coordinate calculations into `cad-geom`.**

The arc closure constructs 3D points. The taper call constructs its foot and span. Calling `StripTurn::at` and `square_to` does not move these remaining calculations out of the application. Put these plain-value geometry calculations in shared helpers. Keep projection, painting, and interaction in the UI.

As per path instructions, SolidCraft “holds state, selection, commands, settings, history and UI, and computes no geometry.” The coding guidelines place plain-value mathematics in the open maths crates.

Also applies to: 259-259

_Sources: Coding guidelines, Path instructions_

## 5099291261 crates/ui-egui/src/canvas/surface_handles.rs:310

** Minor** · **Functional Correctness** · **Quick win**

**Keep the written angle inside the range after snapping.**

In Edit Feature, a two-sided Surface Revolve with `angle2 = 31 deg` gives this handle an upper limit of 329°. The shared `rotation_handle` clamps first, then snaps to 5° increments (`crates/ui-egui/src/canvas.rs:5216-5226`). At that limit, it writes 330°. The resulting 361° sweep is refused by `crates/kernel-solidcore/src/checks.rs:296-297`.

An isolated Rust probe confirmed 360° with a 30° second side and 361° with a 31° second side. Round toward the permitted range, or enforce the range after snapping and text formatting.

## 5099291269 crates/ui-egui/src/preview.rs:1915

** Minor** · **Functional Correctness** · **Quick win**

**Preserve the feature error's certification-retry status.**

With “Certify geometry” off, a parameter-backed pull can build the feature successfully, then leave it with an unretried fast-pass error when `parameters.change` rebuilds it. The parameter command returns success with those feature errors (crates/engine/src/cmd/parameters.rs:535-560).

`broken_later` extracts only the error text. Passing that text through `WorkerResult::settled` sets `unretried` to `false` (crates/ui-egui/src/preview.rs:308-314). The preview therefore displays the error without scheduling the certified retry required by crates/ui-egui/src/preview.rs:1054-1063.

Return the feature error together with its `unretried` flag. Add a regression check that a post-parameter fast refusal schedules certification, while a certified refusal remains settled.

## 5099291279 crates/ui-egui/src/pulled_params.rs:112

** Minor** · **Functional Correctness** · **Quick win**

**Surface Revolve handles can show a different extent from the built feature.**

For a Surface Revolve whose `angle` and `angle2` name the same parameter, the second handle can show a different value from the one the feature builds.

1. Edit Feature loads the stored `angle2`. Both angle fields name the parameter `open`.
2. Pulling a handle sets both fields to `open = 45 deg`.
3. Editing the Angle field to `open = 60 deg` changes only that field. The second field keeps `open = 45 deg`.
4. The handle reads both fields and draws 60° + 45°.
5. Preview and OK build 60° + 60°. Both angles take the value of `open`.

Keep every field that names one pulled parameter at the same value. Alternatively, read the second angle from the same definition that the commit uses. Then the handle and the built feature use the same extent.

Step by step

1. Edit Feature loads a stored `angle2` into the window. (crates/ui-egui/src/dialogs_surface.rs:2552-2555)
2. Pulling a handle sets both angle drafts to `open = 45 deg`. (crates/ui-egui/src/pulled_params.rs:96-105)
3. **The Angle field is edited to `open = 60 deg`, and the second draft keeps `open = 45 deg`. The window has no field for the second draft.** (crates/ui-egui/src/dialogs_surface.rs:1100-1104)
4. The handle extent reads both drafts and draws 60° + 45°. (crates/ui-egui/src/canvas/surface_handles.rs:334-339)
5. The commit keeps only the first `open` definition. It then names `open` in both fields, so both angles are built as 60°. (crates/ui-egui/src/pulled_params.rs:108-118, crates/ui-egui/src/pulled_params.rs:155-164)

**Expected** — The handle shows the extent that OK builds.

**From code** — The handle shows 45° for the second side, but the built feature uses 60° for it.

## 5099291283 crates/ui-egui/src/pulled_params.rs:136

** Minor** · **Functional Correctness** · **Heavy lift**

**Do not require the old parameter value to build before applying the pulled value.**

Set `reach = 0 mm` and add another parameter that reads it, such as `twice = reach * 2`. In a new Extend dialog, use `reach` as the distance and pull the arrow to 5 mm.

The other reader makes `first` false. Apply therefore constructs Extend with `reach` still at zero before changing it to 5 mm (crates/ui-egui/src/dialogs.rs:11965-11969). The constructor rejects zero, and command execution stops before the parameter change (crates/kernel-solidcore/src/surface_extend.rs:256-258, crates/engine/src/lib.rs:8717-8718). The corrected pull cannot be applied.

Construct with the pulled value while preserving the original picks. Do not make successful application depend on whether the old value builds.

