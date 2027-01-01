# Review notes for 45760

## 5115196380 (already declined)
`assets/locales/pending/identification-color-selection.json` line 1

**Minor** · **Maintainability & Code Quality** · **Quick win**

**Add the required attribution row for this locale file.**

Neither `ATTRIBUTION.md` nor `attribution/pending/` contains a row for this asset. Add its author, source, and license in a new pending Markdown file. The STEP export attribution row covers a different JSON file.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset.”

_Source: Coding guidelines_

## 5115196388
`crates/doc/src/eval.rs` line 31877

**Minor** · **Functional Correctness** · **Heavy lift**

**Carry source identity through the placed-tool branch.** A Combine using a translated occurrence resolves the tool through `placed.body(t)` and calls `p.traced()` at `crates/doc/src/eval.rs:31867-31870`. That placed body has `Made::Unknown`, so this branch supplies no lineage for a subsequent pattern to recover its tool-origin marks. Fixing the direct-tool branch below does not cover it. Carry the placed tool's source identity and face provenance into the replay, and check that pattern copies of a Combine with a marked translated tool retain the same contributed-face colors.

## 5115196393
`crates/doc/src/identification_export.rs` line 42

**Minor** · **Functional Correctness** · **Quick win**

**Preserve face opacity when applying face-only marks.**

If an opaque body has a pocket face with opacity `0.25`, marking only the pocket feature causes this code to export that face with opacity `1.0`. Line 39 removes its existing paint, and the replacement uses the body opacity. In contrast, the viewport preserves the face opacity (`crates/engine/src/view.rs:1287-1290`). The STEP adapter forwards the replacement opacity unchanged (`crates/kernel-solidcore/src/step_out.rs:44-50`).

When `marks.body` is `None`, preserve each marked face’s existing opacity before replacing its color. Use body opacity only when the face has no own opacity. Keep the whole-body mark behavior unchanged.

## 5115196404
`crates/doc/src/lineage.rs` line 2211

**Major** · **Functional Correctness** · **Heavy lift**

**Preserve tool marks when a pattern replays a Combine.** Create an unmarked target, create a marked tool immediately before the Combine, consume it in the Combine, then pattern the Combine. Replay restores the tool as `Made::Traced` (`crates/doc/src/eval.rs:37929-37937`), so this guard omits `Earlier`. The copied geometry survives, but its tool-contributed faces can lose their identification color in the view and in opt-in STEP output. Keep the source body identity alongside the restored lineage and carry it through `CopiedTool` naming (`crates/doc/src/history_names.rs:1036-1037`); removing this guard alone is not enough. Add a regression that checks the original and patterned tool faces in the same export.

## 5115196411 (already declined)
`crates/engine/src/lib.rs` line 3765

**Minor** · **Functional Correctness** · **Quick win**

Changes a default: **Keep the existing Component Colors display unless the user opts in.**

Open an existing design with a body identification mark and an unmarked second body. Before this change, enabling Component Colors gives the unmarked body its automatic component color. With this default, it instead retains its normal appearance (crates/engine/src/status_items.rs:263-264; crates/engine/src/view.rs:1265-1271).

Setting `keep_original: false` restores the previous behavior, but users must now change a setting to retain it. Default this option to false in both the engine and UI preference; keep marks-only display opt-in.

No `Changes a default:` declaration appears in the supplied PR description. As per path instructions, “don't change anyone's existing UX defaults unless the change is purely additive.”

_Source: Path instructions_

## 5115196416
`crates/engine/src/schema/inspect.rs` line 311

**Minor** · **Functional Correctness** · **Quick win**

**Reject explicit null in validation for `keep_original` and `clear`.** `schema::issues` accepts null for both optional flags, but the command handler rejects it. Use the same boolean validation as `enabled`, continuing to allow omitted keys, and test both explicit null and omission.

## 5115196420
`crates/engine/src/view.rs` line 1796

**Minor** · **Functional Correctness** · **Heavy lift**

**Preserve face opacity in marks-only pictures.**

For an opaque body with a transparent face and a feature-only mark, `marked_face_looks` retains the face opacity. However, Line 1802 stores only its color and finish. `SceneMesh` receives the body's opacity at Line 1809. The CPU renderer then uses that body-wide alpha (`crates/viewport/src/raster.rs:285-305`).

The new marks-only viewport preserves face transparency, but the picture renders that face opaque. Previously, Component Colors deliberately used body opacity in both paths. Carry face opacity through the picture scene and its renderer so the new mode remains consistent.

## 5115196425
`crates/ui-egui/src/context_menu.rs` line 2169

**Minor** · **Functional Correctness** · **Quick win**

**Use resolved selection membership for Browser body rows.**

When Select All covers more than 10,000 shown bodies, it stores an empty `session.selection` and a whole-body scope (`crates/engine/src/cmd/edit.rs:4774-4794`). This check therefore sets `whole` to false for a selected Browser row. Line 2170 then targets only the clicked body, so choosing an identification color marks one body instead of the selected bodies.

Use resolved `sel_bodies(app)` membership to distinguish selected rows from rows outside the selection. Add a compact Select All regression case beside the explicit-selection tests.

## 5115196431
`crates/ui-egui/src/lib.rs` line 3428

**Minor** · **Functional Correctness** · **Quick win**

**Keep the command’s choice in the open Preferences snapshot.**

Open Preferences, then run `inspect.colored_components` with `keep_original: false`. This updates only the live preference. Saving preferences still writes the previous snapshot, and Preferences Cancel restores that previous value across all open designs (`crates/ui-egui/src/prefs.rs:1824-1851`, `crates/ui-egui/src/prefs.rs:2022-2024`).

Update `snapshot.prefs.keep_unmarked_appearance` too, as the `view.quick_measure` command does at Lines 3249–3250. Cancel should discard Preferences edits, not this separately completed command.

## 5115196438 (already declined)
`crates/ui-egui/src/prefs/fields/graphics.rs` line 62

**Minor** · **Functional Correctness** · **Quick win**

**Changes a default: Component Colors now preserves unmarked appearances without opt-in.**

Previously, with one body marked, unmarked bodies received automatic component colors. This `true` default instead preserves their appearances. Existing preferences also receive this default through deserialization and synchronization (crates/ui-egui/src/prefs.rs:1360, crates/ui-egui/src/prefs.rs:2514-2519).

Unchecking the setting restores the previous behavior, but users must now opt out. Keep the previous behavior as the default and make appearance preservation opt-in. The supplied PR description has no `Changes a default:` declaration.

As per path instructions, “don't change anyone's existing UX defaults unless the change is purely additive and belongs in the application.”

_Source: Path instructions_

## 5115196443
`crates/ui-egui/src/viewport_status.rs` line 26

**Minor** · **Functional Correctness** · **Quick win**

**Hide the Component Colors pill while Surface Types overrides it.**

With identification marks displayed, enable Surface Types. Both settings remain enabled, but `Colouring::of` disables component coloring while Surface Types is active (crates/ui-egui/src/viewport.rs:3245-3247). This guard still permits the pill to say “Marked only,” although the viewport shows surface-type colors. Closing the pill does not remove those colors.

Apply the Surface Types guard here too, or explicitly show that Component Colors is suspended.

## 5115196449
`docs/book/src/guide/files.md` line 170

**Minor** · **Functional Correctness** · **Quick win**

**Document the Show one color exception.**

If a body or ancestor component has **Show one color** enabled, its uniform mark overrides the feature mark. The new assembly test explicitly expects this behavior (`crates/engine/tests/step_export_regressions.rs:1075-1080`). The current wording instead promises feature-first precedence without an exception. Add the exception so users can determine which machining marks the STEP file will contain.

