# Review notes on 46157

## 5118381327 assets/locales/pending/45633-place-surface-on-part.json:1

** Minor** · **Maintainability & Code Quality** · **Quick win**

**Add the required attribution row for this catalog.**

Neither `ATTRIBUTION.md` nor `attribution/pending/` contains an exact row for this file. Add a pending attribution row with its author, source, and license.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset,” with new rows under `attribution/pending/`.

_Source: Coding guidelines_

## 5118381330 crates/doc/src/format/pending/surface-frame-placed-on-part.rs:8

** Minor** · **Functional Correctness** · **Quick win**

**The note understates what an older release sets aside.**

An older release that reads a design with `mirrored` or `space` in any saved surface frame sets aside the whole `render` section. It does not set aside only the unreadable surfaces. Every shot's render setups and render resources become unavailable in that release. The data stays in the file and returns on save.

<details>
<summary>Suggested fix</summary>
<dl>
<dd>
<br>

```diff
--- "a/crates/doc/src/format/pending/surface-frame-placed-on-part.rs"
+++ "b/crates/doc/src/format/pending/surface-frame-placed-on-part.rs"
@@ -4,5 +4,5 @@
 //! when set: a frame that is not mirrored and follows its part is written as before.
 //!
 //! An older design is not rewritten: its frames are not mirrored and follow their parts. The last
 //! release opens a design that has either with a warning about the newer format, leaves out the
-//! surfaces it cannot read and keeps them in the file.
+//! whole `render` section and keeps it in the file.
```

</dd>
</dl>
</details>

## 5118381335 crates/engine/src/cmd/render/surface_place.rs:156

** Minor** · **Maintainability & Code Quality** · **Low value**

**Move the point-to-direction calculation into `cad-geom`.**

This branch computes a direction from coordinates inside the engine. Add a two-point direction helper in the open maths crate and call it here.

As per path instructions, SolidCraft “computes no geometry.” This restriction also applies to application command code.

_Source: Path instructions_

## 5118381339 crates/engine/src/cmd/render/surface_place.rs:162

** Minor** · **Functional Correctness** · **Quick win**

**An unchanged frame at the 1000000 mm repeat limit can be refused.**

The command rebuilds the saved frame before it checks for a no-op request. For a frame whose repeat is 1000000 mm, normalizing the U vector leaves its length one ulp above the limit. The rebuilt frame then fails the range check in `PlanarFrame::validate`, and `check_reach` rejects the request with a "more than 128 repeats" error. The no-op return is never reached.

Example: origin `[0,0,0]`, U `[141421.3562373095,989949.4936611665,0]`, V `[-989949.4936611665,141421.3562373095,0]`, both repeats 1000000 mm, identity body placement. A request with only `name`, `target`, and `preview: true` fails. The same frame with U `[20,0,0]` and V `[0,20,0]` succeeds.

The same rebuild runs for any edit that does not set `repeat_mm`. Turn, mirror, origin, plane, and direction changes on such a frame can hit the same rejection. Moving the unchanged-input return ahead of the rebuild fixes only the empty request. Edits that keep the saved repeat still need the rebuild to preserve a length the command already saved.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. The request sets no plane, origin, direction, repeat, turn, mirror, or space. (crates/engine/src/cmd/render/surface_place.rs:178-185)
2. **The command rebuilds the frame with `TextureFrame::new` before the no-op test. The rebuilt U length becomes 1000000.0000000001.** (crates/engine/src/cmd/render/surface_place.rs:161-163; solidcore/crates/cad-geom/src/texture_frame.rs:92-100)
3. `check_reach` converts the rebuilt frame to `PlanarFrame` and calls `uv`, which calls `validate`. The U length is outside `0.001..=1e6`, so validation fails. (crates/engine/src/cmd/render/surface_place.rs:119-126, 170; crates/doc/src/render_surface.rs:117-119; crates/render/src/job/textures.rs:73-74, 82)
4. The command returns the refusal, and the saved-frame return at lines 178-186 never runs. (crates/engine/src/cmd/render/surface_place.rs:170, 186)

**Expected** — An empty request returns the saved frame without changing the document or undo history.

**From code** — The rebuilt length is checked against the limit before the unchanged frame is returned, so a valid saved frame at the limit is refused.

</dd>
</dl>
</details>

**Required behavior:** A request that changes nothing must return the saved frame. A frame the command saved must not fail the range check because of the rebuild. Choose the mechanism for the edits that keep the saved repeat.

## 5118381342 crates/ui-egui/src/dialogs_surface_place.rs:199

** Minor** · **Functional Correctness** · **Quick win**

**Preserve each untouched repeat independently.**

Changing either field submits both parsed values. However, both fields initially contain six-decimal display text from `length_input::shown`.

In an inch document, a valid U repeat of `0.001 mm` displays as `0.000039 in`. If the user edits only V, this submits U as `0.0009906 mm`, below the permitted minimum. Preview and OK then refuse the placement. Without the V edit, U remains valid because the request omits both repeats.

Keep the exact initial value for each unchanged field, or use round-trip-safe field text. Add a regression test for editing V while leaving U unchanged.

## 5118381346 crates/ui-egui/src/place_gizmo/primitive/sizes.rs:161

** Minor** · **Functional Correctness** · **Quick win**

**Keep the repeat arrows available when a drag reaches a refused size.**

On the 120 mm cover, dragging U down to 0.001 mm passes this arrow’s range but fails the renderer’s 128-repeat limit (`crates/engine/src/cmd/render/surface_place.rs:119-126`). The failed solve removes `repeat_walls`, so this return removes both arrows on the next frame. Moving the pointer back cannot recover the active drag.

Retain handle geometry during a refused drag without accepting the invalid placement. The text fields remain a workaround.

## 5118381350 crates/ui-egui/src/place_gizmo/surface_place.rs:32

** Minor** · **Maintainability & Code Quality** · **Low value**

**Use the repeat length returned by the engine.**

`u.len()` computes a geometric length in the application. The engine already supplies this length as `PlacedFrame.repeat_mm[0]`. Expose and use that value instead.

As per path instructions, SolidCraft “computes no geometry”; new distance calculations belong below the application boundary.

_Source: Path instructions_

## 5118381351 crates/ui-egui/src/render_workspace_library.rs:1670

** Minor** · **Functional Correctness** · **Quick win**

**Show the product canvas when placement starts.**

If a completed image or comparison is open, placement creates the dialog but leaves that viewer active. `render_workspace::show` then returns before placement picking and handles run (`crates/ui-egui/src/render_workspace.rs:3846-3862`). Users must manually close the viewer before they can place the surface.

Return to the product canvas after successful startup. Apply the same behavior to the command-search entry at `crates/ui-egui/src/render_workspace_ribbon.rs:440-442`.

## 5118381352 crates/ui-egui/src/render_workspace_live.rs:316

** Minor** · **Functional Correctness** · **Quick win**

**The placement preview can show A's surface in another shot.**

While the Place Surface on Part window is open, clicking another shot activates that shot and keeps the window open. The live preview then adds the window's surface to the new shot's draft. If the new shot has a binding on the same body, the preview replaces it. The preview shows a surface that the active shot does not hold. Saved data is not changed, and the live draft is restored after each capture. The window still saves to the shot it was opened for.

Show the placed surface only in the shot the window was opened for.

<details>
<summary>Suggested fix</summary>
<dl>
<dd>
<br>

```diff
 impl SurfacePlaceForm {
+    /// The shot the window was opened for.
+    pub(crate) fn setup(&self) -> &str {
+        &self.setup
+    }
     /// Where the pattern would go, as worked out last.
```

```diff
 pub(super) fn surfaces_drawn(app: &SolveApp) -> Option<solidcraft_engine::doc::render_surface::SurfaceBindings> {
-    let (_, surface) = crate::dialogs_surface_place::form(app.dialog.as_ref()?)?.solved()?;
+    let form = crate::dialogs_surface_place::form(app.dialog.as_ref()?)?;
+    // Only the shot the window was opened for shows the placed surface.
+    if form.setup() != app.render_workspace.view.name {
+        return None;
+    }
+    let (_, surface) = form.solved()?;
     let mut surfaces = app.render_workspace.view.draft.surfaces.clone();
```
</dd>
</dl>
</details>

## 5118381355 crates/ui-egui/src/render_workspace_live.rs:484

** Minor** · **Functional Correctness** · **Heavy lift**

**Handle paused Live rendering when starting placement.**

If Live is paused before Place on Part opens, the `live_paused` condition still suspends rendering (crates/ui-egui/src/render_workspace_live.rs:476-494). Startup does not resume Live. The repeat outline and handles move, but the pattern pixels do not update. The user cannot visually check the placement before committing.

Provide a temporary placement preview while preserving the paused setting, or explain that the user must resume Live. The documented placement workflow promises that the live picture shows the proposed placement.

## 5118381357 crates/ui-egui/src/render_workspace_live.rs:613

** Minor** · **Functional Correctness** · **Quick win**

**Keep projection and scene checks when accepting an older picture.**

Render a landscape image, pause Live, change the output to portrait, then open Place on Part without moving the camera. This check returns true. However, `paint` fits the captured dimensions inside the current frame, while picking uses the current output aspect (crates/ui-egui/src/render_workspace_live.rs:303-308, crates/ui-egui/src/render_workspace_live.rs:625-640). Picks and handles therefore use a different projection from the displayed pattern. A click can set the origin to a different face point from the one shown under the pointer.

Ignore surface-placement changes when checking freshness, but retain the captured projection and scene-identity checks.

## 5118381362 crates/ui-egui/src/render_workspace.rs:3930

** Minor** · **Functional Correctness** · **Quick win**

**Clicks on a repeat arrow do not pick the face beneath it in Render.**

While a surface is being placed, the repeat arrows take the press on their stems. A click with no drag on a stem does not reach the Render viewport response, so the face under the stem is not picked. Design already forwards these clicks through `pass_click`. Render should call it too, before the response is read.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. The Place Surface dialog is open with Pattern origin active. The repeat arrows are drawn in the Render view. (crates/ui-egui/src/render_workspace.rs:3963-3967)
2. The user presses and releases on an arrow stem without moving. The arrow's drag widget takes the press. (crates/ui-egui/src/canvas.rs:3977)
3. **Render never calls `pass_click`, so its viewport response does not receive the click.** (crates/ui-egui/src/render_workspace.rs:3873; the only caller is crates/ui-egui/src/viewport.rs:14661)
4. The placement branch checks `response.clicked_by`, which is false, so no face is picked. (crates/ui-egui/src/render_workspace.rs:3924-3934)

**Expected** — The click picks the face under the stem, as it does in Design.

**From code** — Only the Design viewport forwards the arrow's no-drag click to its response.

</dd>
</dl>
</details>

<details>
<summary>Suggested fix</summary>
<dl>
<dd>
<br>

```diff
-    let response = ui.interact(input_rect, ui.scope_id().with("render_preview"), Sense::click_and_drag());
+    let mut response = ui.interact(input_rect, ui.scope_id().with("render_preview"), Sense::click_and_drag());
+    crate::canvas::size_arrows::pass_click(app, &mut response);
```

Call it before `environment::ring_input` and the navigation handling read `response`, as the Design viewport does.

</dd>
</dl>
</details>

## 5118381365 solidcore/crates/cad-geom/src/texture_frame.rs:100

** Minor** · **Functional Correctness** · **Quick win**

**Keep generated repeat lengths inside the accepted range.**

With `normal=Z`, `along=(1,1,0)`, `turn=0`, and `repeat=[1e6,20]`, the constructor accepts the input but produces a U length of `1000000.0000000001`. A focused Rust probe using the constructor source reproduced this result. A repeat of `1` passed.

`PlanarFrame::validate` rejects the generated length (crates/render/src/job/textures.rs:73-74). Thus, `render.surface.place` rejects this documented endpoint during `check_reach` (crates/engine/src/cmd/render/surface_place.rs:162-170). The lower endpoint also fails for `along=(1,17,0)` and repeat `0.001`.

Account for rounding when constructing the vectors. Add endpoint tests that validate the resulting lengths, not only the input lengths.

