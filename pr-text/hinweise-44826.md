# Review findings of 44826, for reading only

## 5100480016 assets/locales/pending/36549-model-hole-axis.json:1

** Minor** · **Maintainability & Code Quality** · **Low value**

**Add the required pending attribution row for this locale file.**

This new file has no exact row in `ATTRIBUTION.md` or `attribution/pending/*.md`. Add its author, source, and licence there. The asset validator exempts pending locales (`xtask/src/assets.rs:81-82`), so this omission does not cause that check to fail.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset.”

_Source: Coding guidelines_

## 5100480025 assets/locales/pending/model-annotate-tools.json:8

** Minor** · **Functional Correctness** · **Quick win**

**Keep size dimensions in the position guidance.**

This says position controls a round hole or boss axis, but the editor also accepts a size dimension between flat faces (`crates/ui-egui/src/model_gdt.rs:335-351`, `crates/engine/src/cmd/annotation_rules.rs:489-510`). This can lead users to think position is unavailable for non-round features. State that the axis behavior applies when a wall or rim is picked, and retain the size-dimension alternative.

## 5100480031 crates/doc/src/annotations.rs:451

** Minor** · **Data Integrity & Integration** · **Poor tradeoff**

**A frame added after its wall is split can create a second group for the same hole.**

Groups keep the face names they had when they were created. `group_of` requires the same face count, so a later pick on a split wall does not match the earlier group. `axis_of` then creates a new group for the same hole. The first frame stays in the first group, and the new frame gets a different group id. Both groups refer to one hole, so the hole has two targets. This does not match the one-group-per-hole intent of the lookup. The existing split test only checks the original frames, so it does not catch this.

Add a case to the split fixture in `crates/engine/src/cmd/drawing_gdt_tests.rs:5952-5955`. Record the first frame's group id. Split the wall, add a position frame on that wall, and assert that both frames share the group id. The current lookup gives the new frame a different id, so this test is expected to fail. Fixing the lookup needs a matching rule that identifies the same whole wall after a split. That rule is a design choice, so no patch is proposed here.

## 5100480040 crates/doc/src/annotations.rs:844

** Minor** · **Functional Correctness** · **Quick win**

**Keep a surface group when its saved name finds several wall pieces.**

A position frame on an unsplit hole wall can be changed to cylindricity after the wall is split. The group keeps its one saved face name, but that name now finds several pieces of the wall.

`controls_for` changes a single-face axis group to a `Face` control whenever the group has one member face. It does not first check that the name still finds one face (crates/doc/src/annotations.rs:843-844). A `Face` control with a name that finds several faces reports `lost` (crates/doc/src/annotations.rs:779-783; crates/doc/src/drawing/dimension.rs:4013). Changing the frame back to position can restore the reference. The surface edit should not lose it, though.

Keep the `Face` control only when the name finds one face. Otherwise keep the group as `GroupOf::Surface`. That group reads `ok` while the wall is still one whole round hole (crates/doc/src/drawing/dimension.rs:4100-4103).

Suggested fix

```diff
--- "a/crates/doc/src/annotations.rs"
+++ "b/crates/doc/src/annotations.rs"
@@ -840,11 +840,11 @@
             _ => None,
         };
         match &controls {
             ModelControls::Group { id, of: GroupOf::Axis, at } if !axis_takes(characteristic) => match member(annotations, *id).as_deref() {
-                Some([face]) => ModelControls::Face { face: face.clone(), at: *at },
+                Some([face]) if self.finds_one(model, Reference::Face(face)) => ModelControls::Face { face: face.clone(), at: *at },
                 Some(_) => ModelControls::Group { id: *id, of: GroupOf::Surface, at: *at },
                 None => controls,
             },
             ModelControls::Group { id, of: GroupOf::Surface, at } if axis_takes(characteristic) => {
                 let whole = member(annotations, *id).is_some_and(|faces| self.whole_round_wall(model, &faces).is_ok());
                 if whole { ModelControls::Group { id: *id, of: GroupOf::Axis, at: *at } } else { controls }
```

## 5100480054 crates/engine/src/cmd/annotation_rules.rs:197

** Minor** · **Functional Correctness** · **Quick win**

**Compare whole-feature identities for axis controls.**

If datum A is on a hole’s rim, a new position frame on that same rim can name A without a `self_datum` finding. The datum remains `Place::Model` with `edge=true` (crates/doc/src/drawing/dimension.rs:1894). The frame becomes `Place::Axis` with the canonical wall face and `edge=false` (crates/doc/src/drawing/dimension.rs:2441-2445).

The comparison also misses a datum or measured dimension tied to a noncanonical patch of a split wall. A surface group can retain that patch as its first face because group creation preserves the original pick (crates/doc/src/drawing/dimension.rs:2404-2422).

For axis comparisons, canonicalize both sides to the same whole-hole identity. Preserve exact edge identity when a rim has no whole round feature behind it.

## 5100480065 crates/engine/src/cmd/annotation_rules.rs:429

** Minor** · **Functional Correctness** · **Quick win**

**Validate the complete group before deriving its rule element.**

Commands do not create grouped datums, but a saved file can already contain one. If its single member’s first face still resolves to a whole cylinder and a later face is lost, this line discards the lost face and returns the first face’s axis.

`annotation.check` reports the datum as lost, but separately uses `datums_of` to judge other frames (crates/engine/src/cmd/annotation_check.rs:67-77, crates/engine/src/cmd/annotation_check.rs:98-107). Those frames can receive a definite `angle_mismatch` based on an unresolved datum instead of an unchecked result.

Check the complete member status before reading its representative face. Return `Element::UNKNOWN` when any member face is lost.

## 5100480074 crates/engine/src/cmd/annotation.rs:843

** Minor** · **Functional Correctness** · **Quick win**

**Unnamed position choices can report a hole's own diameter datum as `self_datum`.**

When `annotation.choices` gets a position pick on a hole wall with no datums named, and datum A is dimensioned on that same hole's diameter, the answer can say "it is datum A itself" with rule `self_datum`. The `nameable` filter runs on the raw wall element (annotation.rs:907, annotation.rs:915). A diameter datum does not compare equal to that raw wall, so A stays in the candidate list. Line 842 then judges Position against the hole's axis. A's diameter matches that axis when both resolve to the same wall part, so `datum_is_another` reports a mismatch (annotation_rules.rs:318-319). The choice then carries `why_not` and `rule: self_datum`, although the user has not named A. `annotation.frame.add` still accepts the choice (annotation.rs:124).

Build the candidate list for unnamed picks with `rules::nameable` against the element that each characteristic is judged on. For Position, that is the axis. Keep explicitly named datums unchanged, so a deliberate self-datum still produces a finding.

Step by step

1. The user asks `annotation.choices` for Position on a hole wall. No datums are named. (annotation.rs:913-915)
2. `picked` filters the known datums with `nameable(&known, &on)`, where `on` is the raw wall. Datum A's diameter does not match it, so A stays. (annotation.rs:907, annotation.rs:915; annotation_rules.rs:485-487)
3. **`fits` judges Position against the axis, not the raw wall, and the list still contains A.** (annotation.rs:842-843)
4. `datum_is_another` finds that A's measured wall equals the axis and reports `self_datum`. (annotation_rules.rs:195-196, annotation_rules.rs:318-319)

**Expected** — A is excluded from the candidates, because it is the feature itself.

**From code** — A is kept as a candidate and reported as the feature's own datum.

## 5100480080 crates/engine/src/cmd/component_clone_annotations_tests.rs:237

** Minor** · **Maintainability & Code Quality** · **Low value**

**Remove the new engine-layer distance calculation.**

This assertion adds a geometric distance calculation under `crates/**`. Reuse `near` to compare each copied leader with its original point translated by `[0, 60, 0]`. If a new geometric primitive is necessary, it belongs in `solidcore/crates/solidcore`.

This is a test-only layer violation, not a product geometry defect. As per path instructions, “Flag any new geometric computation here,” including “a distance or area.”

_Source: Path instructions_

## 5100480085 crates/ui-egui/src/model_gdt.rs:635

** Minor** · **Functional Correctness** · **Quick win**

**Position can stay refused after undo while the GD&T tool is open.**

The tool caches whether the picked face is the wall of a whole round hole or boss (`k.round`). It recomputes that value only when the selected item changes (`crates/ui-egui/src/model_gdt.rs:635-639`). Undo and Redo close only an open feature editor, so a new GD&T tool stays open (`crates/ui-egui/src/lib.rs:5232-5234`). If the pick is a wall of a hole that a cut has opened, the cache stores `false`. After the cut is undone, the hole is whole again, but the cached `false` remains. The tool then treats the pick as a surface (`crates/ui-egui/src/drawing_workspace/gdt.rs:148-151`), and frame validation refuses Position with the "needs a whole hole" reason (`gdt.rs:176-180`, `gdt.rs:238`). Any other model change that alters whether the hole is whole, while the tool is open, leaves the same stale value.

Reselecting the face or reopening the tool recomputes the value. Until then, Position stays refused.

Re-evaluate whether the pick is a whole round hole or boss when the model changes, not only when the pick changes. Keep the `surface_for` and `axis_lost` values that `set_round` stores for a saved frame. A per-frame call to `set_round` must not overwrite them.

Step by step

1. The GD&T tool is open with a pick on a wall of a hole that a cut has opened. `is_round` returns `false`, and the cache stores `false`. (`crates/ui-egui/src/model_gdt.rs:635-639`)
2. The user runs Undo. The tool stays open, and the selected item is unchanged. (`crates/ui-egui/src/lib.rs:5232-5234`)
3. **The next `rows` call keeps the cached `false`, because the guard compares only the selected item.** (`crates/ui-egui/src/model_gdt.rs:635`)
4. `feature_for` returns `Surface`, and frame validation refuses Position. (`crates/ui-egui/src/drawing_workspace/gdt.rs:148-151`, `gdt.rs:238`)

**Expected** — The hole is whole again after undo, so the axis is available and Position is accepted.

**From code** — The cache still holds `false`, and Position stays refused until the face is reselected.

## 5100480090 crates/ui-egui/src/model_gdt.rs:1376

** Minor** · **Maintainability & Code Quality** · **Low value**

**Replace the test’s geometric rim classification with an existing exact lookup.**

This new predicate computes coordinate distances over mesh points to identify the rim. Use an existing edge-reference lookup instead. Any required new geometric computation belongs in a kernel primitive in `solidcore/crates/solidcore`.

As per path instructions, “Flag any new geometric computation here,” including “a distance.” The supplied rule has no test exemption. This concern is limited to test code.

_Source: Path instructions_

