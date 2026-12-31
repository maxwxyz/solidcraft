# Bot-Hinweise zu 44923, Kopf 1a999a95464313bb0ff6ed34e11e62e7e5af08a8

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5105500251 assets/locales/pending/measure-offsets-along.json:1

** Minor** · **Maintainability & Code Quality** · **Low value**

**Add the required attribution row.**

Neither `ATTRIBUTION.md` nor `attribution/pending/` contains a row for this new asset. Add its provenance and license in `attribution/pending/measure-offsets-along.md`. The asset checker exempts pending locale files, so this is a documentation requirement, not a demonstrated checker failure.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset,” with new rows staged in `attribution/pending/<slug>.md`.

## 5105500257 assets/locales/pending/measure-offsets-along.json:2

** Major** · **Functional Correctness** · **Quick win**

**Add the new keys to the complete catalogs.**

This file adds ten English keys. `assets/locales/pending/measure-offsets-in-view.json:3` adds another. All eleven keys are missing from Arabic, Hebrew, Japanese, Vietnamese, and Chinese, including the merged pending and shared catalogs.

This adds 55 completeness errors. `xtask/src/i18n.rs:135-143` makes the check fail, and `.github/workflows/ci.yml:992` runs that check.

Add the five locales to both pending files. `CONTRIBUTING.md:479-483` requires new English messages in every complete catalog.

## 5105500261 crates/ui-egui/src/dialogs_dense.rs:2997

** Minor** · **Functional Correctness** · **Quick win**

**Return to Items after the Part axes button fills the frame.**

This assignment bypasses the active-input reset used by normal frame picks. Set `d.active` to `0` and clear the waiting-pick state after applying the suggestion.


Step by step
<dl>
<dd>
<br>

1. Measure two faces of one component, then activate the empty **Offsets along** field.
2. Click **Part axes**. **The button fills the frame but leaves that input active.** (crates/ui-egui/src/dialogs_dense.rs:2996-2998)
3. Pick another face. The single active frame input receives the pick, so the frame changes while Items remain unchanged. Normal frame picks explicitly return to Items. (crates/ui-egui/src/dialogs.rs:4075-4122)

**Expected** — The next pick updates Items.

**From code** — The next pick replaces the suggested frame.

</dd>
</dl>

## 5105500267 crates/ui-egui/src/dialogs_dense.rs:3362

** Minor** · **Functional Correctness** · **Quick win**

**Describe picked-frame offsets in the toggle help.**

This help text says “Show world-axis component dimensions” (`assets/locales/en.json:6520`). With a picked frame, the toggle instead controls that frame’s offsets, including square/along or along/across values. Update the shared help text to describe offsets in the selected frame.

## 5105500271 crates/ui-egui/src/measure_frame.rs:97

** Minor** · **Maintainability & Code Quality** · **Heavy lift**

**Frame-leg point construction belongs in solidcore, not the UI crate.**

`crates/ui-egui/src/measure_frame.rs` builds model-space leg points from frame coordinates at lines 96-97. The plane and axis branches repeat the same construction at lines 107 and 111. The layer rules for `crates/` and `apps/` say these crates hold state, selection, commands, settings, history and UI, and compute no geometry. Any new coordinate computation there must move to the layer that owns it.

Move the leg-point construction out of this file. Put it in a solidcore maths crate for plain point and vector values, or in a solidcore kernel primitive if it needs body data. Then have the UI call that function. Keep labels, colors and painting in `measure_frame.rs`.
