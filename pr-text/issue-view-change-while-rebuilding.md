# Title

Named views saved, renamed or deleted while a design is still being rebuilt are lost

# Text

When you open a design that another version of SolidCraft saved, the app can show the saved model at once and rebuild the design in the background. Most commands wait for the rebuild and run after it. The commands for named views do not wait. They change the design that is only shown for now, and this change is gone when the rebuilt design takes its place. No message says so.

## Steps

1. Take a design that needs some time to rebuild, with one named view in it. It must be saved by another version of SolidCraft, so that the app shows the saved model first.
2. Open it.
3. While it is still being rebuilt, open **Named Views** in the Browser and do one of these:
   - choose **New Named View**
   - rename the named view
   - delete the named view
4. Wait until the rebuild is done.

## Expected

The change is still there after the rebuild. Or the app says that it waits for the rebuild and makes the change then, as it does for other edits.

## Actual

The change shows in the Browser at first. After the rebuild, the new view is gone, the renamed view has its old name, or the deleted view is back. Undo cannot bring the change back, because the undo steps of the replaced design are gone too.

## Cause

The line numbers are for `main` at 50711ff1fb.

- `waits_for_rebuild` in `crates/engine/src/lib.rs` (line 3210) lets every command that starts with `view.` run at once. Most of these only change what the screen shows. `view.save`, `view.rename` and `view.delete` change the design: `view_save`, `view_rename` and `view_delete` in `crates/engine/src/cmd/browser.rs` (lines 3217, 3421 and 3438) write to `named_views` of the document.
- `provisional_refusal` in `crates/engine/src/lib.rs` (line 3476) uses the same rule, so the engine does not refuse them either.
- The app asks the same rule in `crates/ui-egui/src/lib.rs` (line 2742) before it puts a command in the queue for the rebuilt design.
- `replace_provisional` and `replace_provisional_behind` in `crates/ui-egui/src/documents.rs` (lines 3255 and 3261) then replace the whole session, with its document, by the rebuilt one. That one was read from the file, so it does not have the change.

`view.set_home`, `view.reset_home`, `view.frame` and `view.plane_size` also write to the document and follow the same rule. They should have the same problem.

## Affected versions

- v0.78.0 (318a4414547): yes
- `main` at 50711ff1fb: yes

This was read from the code of both versions. It was not reproduced in the app or with a test.

## Suggested fix

Let the `view.` commands that change the design wait for the rebuild, and let only those that change the screen run at once. An explicit list in `waits_for_rebuild` is enough: `view.save`, `view.rename`, `view.delete`, `view.set_home`, `view.reset_home`, `view.frame` and `view.plane_size`. The existing queue then runs them on the rebuilt design in the order they were asked for, and the status line says that they wait.

Two things to check with it:

- `save_view` in `crates/ui-egui/src/browser.rs` reads the name of the new view from the reply. A waiting command has no name yet, so callers must cope with that. The camera is part of the parameters, so the view is saved as it was when the user asked for it.
- A test can go beside those for the rebuild queue in `crates/ui-egui/src/file_load.rs`: show a provisional design, save, rename and delete a view, bring in the rebuilt design, and check its named views.

#44987 does this for `view.pmi.add` and `view.pmi.remove`, which are new there. It does not change the commands above.
