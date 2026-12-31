# Bot-Hinweise zu 44987, Kopf 785d29531f33d55fbbba493ee3efaab51ec04eac

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5105552121 crates/engine/src/cmd/annotation.rs:290

** Minor** · **Functional Correctness** · **Quick win**

**Validate the proposed annotations during dry runs.**

This condition skips `probe.validate()` when `dry_run` is true. An offset edit with a frame attached to an already-lost dimension therefore reports success during the dry run but fails during commit.

The discrepancy also exists independently of lost dimensions. A permitted datum coordinate of `999999999` becomes `1000000059` when the parallel destination plane’s origin shifts by `-60` along that axis. Commit rejects this coordinate under `check_at`; the dry run reports success (crates/doc/src/annotations.rs:390-391).

Build and validate the probe for both paths. Gate only the document assignment on `!request.dry_run`.

## 5105552127 crates/engine/src/cmd/annotation.rs:347

** Major** · **Data Integrity & Integration** · **Quick win**

**Preserve already-lost dimensions when saving the refreshed sketch.**

If a dimensioned hole disappears from a whole-face projection, an offset edit can silently delete its saved dimension and tolerance. Any named-view reference then points to a missing item. Undo can recover the edit.


Step by step




1. Suppress a hole whose diameter measures its rim in a projected face.
2. `plane_now_in` produces a display sketch without that dimension. Refresh removes unresolved kept constraints (crates/engine/src/cmd/sketch_project.rs:1111-1120, crates/sketch/src/link_kept.rs:198-215).
3. The refusal check skips the dimension because it was already lost (crates/engine/src/cmd/annotation.rs:326).
4. **This assignment saves the display sketch without the authored dimension.** If a frame or datum controls that dimension, final validation instead refuses the edit (crates/doc/src/annotations.rs:412-414).

**Expected:** Keep the lost dimension so it can recover when the hole returns.

**From code:** The dimension is removed, or its attached control prevents the offset edit. This is a source trace, not an executed test.




Preserve the saved dimensions before committing, as `refresh_for_edit` does. Add a suppress → offset → unsuppress regression test.

## 5105552131 crates/engine/src/cmd/browser.rs:144

** Minor** · **Data Integrity & Integration** · **Quick win**

**Defer PMI membership edits until the rebuild finishes.**

The new commands inherit the `view.*` exemption in `waits_for_rebuild` (`crates/engine/src/lib.rs:2859-2862`). This lets **Show in View** report success while changing only the provisional document.


Step by step




1. Open a design that shows a provisional model during its rebuild.
2. **`view.pmi.add` or `view.pmi.remove` runs immediately**, instead of entering the rebuild queue (`crates/ui-egui/src/lib.rs:2604-2608`).
3. The UI reports success (`crates/ui-egui/src/named_view_pmi.rs:120-129`).
4. Rebuild completion replaces the session and discards the membership edit (`crates/ui-egui/src/documents.rs:2958`, `crates/engine/src/lib.rs:3424`). The replay hook covers only `view.apply` (`crates/ui-egui/src/lib.rs:2687-2688`).

**Expected:** The accepted membership edit survives the rebuild.

**From code:** The edit disappears, and the user must repeat it.





Make both commands wait in `waits_for_rebuild`, so the existing queue executes them against the rebuilt document.





Also applies to: 150-150

## 5105552137 crates/engine/src/cmd/browser.rs:3302

** Minor** · **Functional Correctness** · **Quick win**

**Restore the current-view identity when undoing a rename or deletion.**

These assignments change `shown_view`, but undo restores the document and visibility without restoring that field (`crates/engine/src/cmd/edit.rs:637`, `crates/engine/src/cmd/edit.rs:670`).


Step by step




1. Restore PMI view `Hole`, then rename it to `Bore`.
2. Undo the rename.
3. **The document contains `Hole`, but `shown_view` still contains `Bore`.**
4. `shown_view()` returns `None` (`crates/engine/src/view_pmi.rs:60-62`). New UI annotations therefore stop joining the restored view (`crates/ui-egui/src/named_view_pmi.rs:43-45`).

Deleting the current view and undoing the deletion similarly leaves `shown_view` as `None`.

**Expected:** Undo restores the view’s identity with its name and contents.

**From code:** Automatic membership stops until the user restores the view again.





Include these identity transitions in undo and redo handling.





Also applies to: 3314-3314

## 5105552142 crates/engine/src/cmd/drawing_gdt_tests.rs:994

** Minor** · **Functional Correctness** · **Quick win**

**Assert the moved frame’s stored identifier.**

This assertion proves only that the saved references did not change. A move that assigns the frame a new identifier but returns the original identifier would still pass these checks. The status check does not validate view membership, and Line 997 reuses only the datum identifier.

Compare `on.frames[0].id` with the original `frame` identifier before undo. This makes the test detect broken saved references after a move.

## 5105552146 crates/mcp/src/tests.rs:3929

** Minor** · **Functional Correctness** · **Quick win**

**Assert that the datum remains visible.**

Applying `Photo` with `pmi: true` would hide the datum through `visibility.hidden_folders`, while leaving the plane’s `hidden` flag false. This assertion therefore accepts the mutation that the test promises to detect. (`crates/engine/src/view_pmi.rs:284-308`, `crates/engine/src/view_pmi.rs:329-332`)

The PNG comparison uses a picture taken before the datum existed, so it does not establish that the datum stayed visible. Retain the datum ID and assert its item visibility, or compare the visibility state before and after the screenshot.

## 5105552151 crates/ui-egui/src/browser.rs:4204

** Minor** · **Functional Correctness** · **Quick win**

**Preserve the last-restored view when saving a camera-only view.**

Restore PMI view A, save camera-only view B with **New Named View**, then place a datum. Line 4204 replaces `shown_view` with B. `joined()` rejects B because it has no PMI, so the datum joins no view despite A being the last-restored view (`crates/ui-egui/src/named_view_pmi.rs:43-46`).

Keep the join target unchanged for this save. The stated contract says new PMI joins the last-restored PMI view.

## 5105552154 crates/ui-egui/src/file_load.rs:2580

** Minor** · **Data Integrity & Integration** · **Quick win**

**Preserve the last-restored view identity, not only the camera.**

During a provisional rebuild, restoring PMI view A and then camera-only view B causes the next annotation to join A incorrectly. Preserve the preview’s last-restored view identity separately from its pending PMI replay.


Step by step




1. Restoring A queues its PMI replay.
2. Restoring camera-only B sets `shown_view` to B but returns no `pmi` field. The replay hook therefore leaves A queued. (`crates/engine/src/cmd/browser.rs:3248-3267`, `crates/ui-egui/src/lib.rs:2687-2688`)
3. **After replacement, replaying A sets `shown_view` back to A.** This block restores only the camera. (`crates/ui-egui/src/file_load.rs:2573-2580`)
4. The next GUI annotation receives A in `views`. (`crates/ui-egui/src/named_view_pmi.rs:43-45`, `crates/ui-egui/src/model_gdt.rs:797-815`)

**Expected** — A’s PMI remains visible, but new annotations join no view because B is camera-only.

**From code** — New annotations join A. Restoring a standard Browser view after A has the same problem because that path only clears `shown_view`. (`crates/ui-egui/src/browser.rs:4164-4169`)





Keep A’s visibility replay; discarding it would lose the PMI that B deliberately leaves unchanged.

## 5105552161 crates/ui-egui/src/named_view_pmi.rs:162

** Minor** · **Data Integrity & Integration** · **Quick win**

**Clear earlier selections before selecting a PMI row.**

The row pick leaves the model selection and other Browser picks intact. Repeated Delete can therefore remove an earlier selection after removing the PMI row.


Step by step




1. Select an unlocked body, then plain-click a saved view’s PMI row.
2. **The handler stores `picked_view_pmi` without clearing the body selection.** (`crates/ui-egui/src/named_view_pmi.rs:161-162`)
3. The first Delete removes view membership and consumes the row pick. (`crates/ui-egui/src/named_view_pmi.rs:146-152`)
4. The next Delete falls through to the retained body selection. (`crates/ui-egui/src/delete.rs:105-120`)

**Expected** — Repeated Delete does not act on a selection that predates the PMI row click.

**From code** — The earlier body becomes the deletion target. No runtime probe was run.





Clear the model selection, `picked_components`, and other Browser picks before storing the PMI row pick. Store the new pick last, because `select.clear` also clears folder picks.
