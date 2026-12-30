# Review findings of 44644, for reading only

## 5100374228 assets/locales/pending/39321-follow-the-model.json:1

** Minor** · **Maintainability & Code Quality** · **Quick win**

**Add the required attribution row.**

This new JSON file has no exact row in `ATTRIBUTION.md` or `attribution/pending/`. Add its author, source and licence in `attribution/pending/39321-follow-the-model.md`.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset.”

_Source: Coding guidelines_

## 5100374233 crates/doc/src/clipboard.rs:999

** Minor** · **Functional Correctness** · **Quick win**

**Followed construction axes keep the original id after a component clone.**

A component clone that copies a feature which follows a construction axis keeps the original axis id. The copy follows the original axis, not its own copied axis. Editing the copied axis does not change the copied direction. Editing the original axis does.

The typed reference pass skips this reference. `GeoRef` visits only `PlacedEdge` bodies in its `Walk` impl (crates/doc/src/walk.rs:904-914). The followed-direction remap then calls `remap_geo`, which has no `GeoRef::Axis` arm (crates/doc/src/clipboard.rs:422-459). The clone check accepts the axis because the axis is in the copied set (crates/doc/src/clipboard.rs:597).

Map the axis id once, in the followed-direction loop. Do not add the arm to `remap_geo`. Revolve, Coil and circular-pattern axes already reach `remap_geo` and their construction-axis ids are remapped by `remap_owner`. An `Axis` arm in `remap_geo` would map those ids twice.

Suggested fix

```diff
--- "a/crates/doc/src/clipboard.rs"
+++ "b/crates/doc/src/clipboard.rs"
@@ -995,9 +995,14 @@
         {
             remap_plane(plane, ids, bodies, 0, placements, frozen_body_imports, frozen_faces)?;
         }
         for line in self.kind.followed_directions_mut() {
+            if let crate::construct::GeoRef::Axis { feature } = line
+                && let Some(new) = ids.get(&feature.0)
+            {
+                feature.0 = *new;
+            }
             remap_geo(line, ids, bodies, 0, placements, frozen_body_imports, frozen_faces)?;
         }
         match &mut self.kind {
             // An attached side keeps its chain's edges, and its pins, by name.
             K::SurfaceTspline { attached, start, sewn, .. } => {
```

## 5100374244 crates/engine/src/cmd/clipboard.rs:751

** Minor** · **Functional Correctness** · **Quick win**

**Update the author path when a pasted draft retains an external face.**

Copy a root body and its Draft, but leave the neutral face’s body behind. Paste them into an identity-placed component. This branch skips `anchors.apply`, so the anchor keeps `author_path=[]`. The pasted feature now belongs to the destination component (crates/engine/src/cmd/clipboard.rs:968).

During evaluation, `FaceAnchor::author_frame` rejects that empty path for a non-root author (crates/doc/src/face_anchor.rs:146-152). Paste adds a failed feature and reports it in `errors`.

Update the external anchor’s author path and frame while retaining its source identity, or convert it to a fixed plane with a note. The same case affects Parting Draft.

## 5100374249 crates/engine/src/frames.rs:1245

** Minor** · **Functional Correctness** · **Quick win**

**Preserve attachments for offset bodies in the active component.**

A body frame includes `model_body_offset`, not just its component placement (crates/doc/src/assembly.rs:1947-1950). Therefore, a non-identity offset makes this comparison fail even when the drafted body belongs to the active component. The following code then saves a fixed plane instead of the requested face attachment.

This affects new Draft and Parting Draft picks on legacy offset bodies. Later face edits do not move the draft plane. Face capture supports these offsets, and draft resolution already removes the drafted body's offset (crates/doc/src/draft_plane.rs:29-33).

Use component ownership to distinguish the documented cross-component limitation. Preserve attachments for supported same-component picks.

## 5100374258 crates/engine/src/frames.rs:1259

** Minor** · **Functional Correctness** · **Quick win**

**Preserve the warning when a followed pick becomes fixed.**

When the drafted body has a different frame, this object removes the face metadata. `draft_plane` then reads an explicit plane and returns no note (crates/engine/src/cmd/features.rs:10714-10715). Its cross-component warning cannot run.

A user can leave **Follow the model** enabled and receive a fixed plane without the promised explanation. Carry a fallback note through this conversion and include it in the command reply. Do not warn when the user explicitly selected a fixed pick.

## 5100374268 crates/ui-egui/src/dialogs.rs:13001

** Minor** · **Functional Correctness** · **Quick win**

**Square faces silently keep a fixed point when Follow the model is on.**

With **Follow the model** on, a To Object face that stands square to the Revolve axis is dropped from the command. The command then sends the picked point, so the stop stays at a fixed angle and does not follow the model. The PR description says this case is refused when the option is on, and the fixed-point fallback applies only when the option is off. The form tooltip does not mention the fallback.

Decide which behavior is intended. If refusal is intended, send the face and let evaluation refuse it, then update `square_to_axis` and the test in `round_pick_tests.rs` that pins the fallback. If the fallback is intended, state it in the form and in the PR description. Confirm that Follow-off behavior is unchanged in either case.

Step by step

1. The user picks a flat face that is square to the Revolve axis as To Object, with Follow the model on. (crates/ui-egui/src/dialogs.rs:13001)
2. **The face is filtered out because `square_to_axis` is true.** (crates/ui-egui/src/dialogs.rs:13001, crates/ui-egui/src/dialogs.rs:15465-15466)
3. The command keeps the picked point as `p["to"]`. (crates/ui-egui/src/dialogs.rs:13002-13007)

**Expected** — The PR description says the square face is refused when the option is on. (PR objectives)

**From code** — The point is sent and the revolve stops at a fixed angle. (crates/ui-egui/src/dialogs.rs:13001-13007; crates/ui-egui/src/round_pick_tests.rs:757-760)

## 5100374279 crates/ui-egui/src/dialogs.rs:13003

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Allow Follow the model to detach an edited Revolve target.**

A followed To Object face reopens as a `Sel::Vertex` placeholder. Therefore, `face` is `None`, and this condition retains the face reference even when `follow` is false. With a world-axis Revolve, the placeholder also hides the option entirely.

Restore the actual face pick and send an explicit detachment signal. Sending the unchanged point alone is insufficient: the edit handler restores its old reference. Preserve that compatibility behavior for unchanged edits.

Step by step

1. Edit Feature restores a face target through a vertex placeholder and `REVOLVE_TO_FACE`. (`crates/ui-egui/src/dialogs.rs:16865-16876`)
2. **The `face.is_none()` branch retains the reference when Follow the model is off.** (`crates/ui-egui/src/dialogs.rs:13001-13004`)
3. Without a straight-edge axis, the placeholder does not qualify for the checkbox. (`crates/ui-egui/src/follow_model.rs:63-68`)
4. Merely changing the output to the stored point still restores `to_ref` during redefine. (`crates/engine/src/cmd/edit.rs:6679-6691`, `crates/engine/src/cmd/edit.rs:7333-7337`)

**Expected** — Explicitly disabling Follow the model detaches the target.

**From code** — The target remains followed.

## 5100374290 crates/ui-egui/src/dialogs.rs:15246

** Minor** · **Functional Correctness** · **Quick win**

**Apply the saved direction sense only to the same line.**

Edit a pattern whose followed direction is `-Y`. Clear that direction, then pick a different sketch line drawn along `+Y`. `clear_input` removes `dir1`, but leaves `FOLLOWED_DIRECTIONS`. This code then compares the new line with the old `-Y` vector and reverses the new pick to `-Y`. A fresh dialog returns `+Y` for that same pick.

Check reference identity before preserving the old sense. Also clear the corresponding saved slot when the user clears the input. (`crates/ui-egui/src/dialogs.rs:6771-6775`, `crates/ui-egui/src/dialogs.rs:7533-7547`, `crates/ui-egui/src/dialogs.rs:15244-15248`)

## 5100374298 crates/ui-egui/src/dialogs.rs:16498

** Minor** · **Data Integrity & Integration** · **Quick win**

**Missing followed faces can be replaced silently on OK.**

When a Draft or Parting Draft follows a face whose name no longer resolves, the edit dialog keeps a different planar face that lies at the saved point. OK then sends that face. The redefine stores it in place of the unresolved reference. The failure needs another planar face at that point. The form shows the replacement before OK, and the user can undo it or pick again, so the impact is limited.

Keep the reference unresolved when the named face is not found. Clear the point-based pick in `refill_followed_face`, so OK waits for an explicit new pick. This one change covers both the Draft neutral plane and the Parting Draft plane.

Step by step

1. An upstream edit removes or renames the followed face. Another planar face lies at the saved point. Edit Feature opens with Follow the model on.
2. Parting Draft restores its plane from the saved point. (crates/ui-egui/src/dialogs.rs:16442, crates/ui-egui/src/dialogs.rs:17192-17193)
3. **The named lookup fails, and the helper leaves the point-based pick in place.** (crates/ui-egui/src/dialogs.rs:16496-16503)
4. OK sends the picked face as a followed value, because `follow` is on. (crates/ui-egui/src/dialogs.rs:13199-13201)
5. The redefine stores that face in place of the missing reference. (crates/engine/src/cmd/sketch_face.rs:46-50, crates/engine/src/cmd/edit.rs:7684-7715)

**Expected** — The missing reference stays unresolved until the user picks a face.

**From code** — The stored target changes to the other face without a new pick.

Suggested fix

```diff
 fn refill_followed_face(s: &Session, d: &mut Dialog, plane: &PlaneRef, input_index: usize) {
-    if let PlaneRef::Face { anchor: Some(anchor), name: Some(name), at, .. } = plane
-        && let Some(face) = named_refill_on_body(s, &anchor.target.body, name, *at)
-        && let Some(input) = d.inputs.get_mut(input_index)
-    {
-        input.items = vec![face];
-    }
+    if let PlaneRef::Face { anchor: Some(anchor), name: Some(name), at, .. } = plane
+        && let Some(input) = d.inputs.get_mut(input_index)
+    {
+        // A missing named face leaves no pick, so OK waits for an explicit one.
+        input.items = named_refill_on_body(s, &anchor.target.body, name, *at).into_iter().collect();
+    }
 }
```

## 5100374309 crates/ui-egui/src/prefs/fields/unpaged.rs:155

** Minor** · **Maintainability & Code Quality** · **Quick win**

Changes a default: **Keep model-following picks opt-in unless maintainers have approved this change.**

Previously, new picks stored fixed axes, planes, or directions. This default enables references for:
- Straight-edge axes in Revolve, Surface Revolve, Circular Pattern, and Plane at Angle.
- Flat-face To Object in Revolve.
- Flat-face planes in Draft and Parting Draft.
- Directions in Rectangular Pattern, Sweep, Surface Sweep, Ruled Surface, and Split Face.

Turning **Follow the model** off preserves the previous behavior. The supplied PR summary discloses the default change, but it does not provide the exact `Changes a default:` line or confirm maintainer agreement. Link that agreement or default this option to `false`.

As per path instructions, “don't change anyone's existing UX defaults unless the change is purely additive and belongs in the application.”

_Source: Path instructions_

## 5100374319 docs/book/src/guide/features.md:1010

** Minor** · **Functional Correctness** · **Quick win**

**State that turning the option off fixes the pick.**

This wording says **Follow the model** disables following. The implementation does the opposite: enabling it keeps the reference; disabling it keeps the current position (`crates/ui-egui/src/dialogs.rs:15239-15248`).

Use: “Follow the model is on by default. Turn it off to keep the place the pick has now.” Apply the same correction at `docs/feature-patterns.md:43-44`.

