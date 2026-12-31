# Title

Double-click on a saved view named "Front", "Top", "Right" or "Home" turns to the standard view

# Text

A saved view may have the name of a standard view. A double-click on it in the Browser then does not restore it.

Steps:

1. Turn the model so that it stands at an angle.
2. Save the view under Named Views and rename it to "Front".
3. Turn the model again.
4. Double-click the saved view "Front" in the Browser.

Expected: the camera of the saved view comes back.

Actual: the model turns to the standard front view.

Cause: the row of a saved view calls `restore_view` in `crates/ui-egui/src/browser.rs`. That function looks for a standard view of that name first. `restore_saved_view` in the same file does it right.

How this was checked: read in the code of `main` at bbf3c1b300 and in #38951 at 25e756b59a. The steps were not run by hand in the app there. The branch for #36554 has the fix and a test for it (`a_named_view_lists_its_pmi_and_delete_takes_it_out_of_the_view`), which passes.
