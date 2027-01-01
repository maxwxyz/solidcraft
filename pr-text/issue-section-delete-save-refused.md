# Section Analysis: Save is refused after deleting the saved section the window was opened on

### What happens

A saved section of two planes that is not on show is opened for editing, and then deleted from the Saved sections list in that same window. The window stays open as a new plane. Save is then refused with "no saved section `Section 1` with a plane 1", and every further Save is refused the same way. Only closing the window helps.

### Steps

1. Make a box of 40 by 30 by 20 mm.
2. Cut it with a section on XY at 10 mm, and add a second section plane on XZ at 10 mm.
3. Save the section as "Pair", then clear the section so nothing is cut.
4. In the browser, right-click "Pair" under Analysis and choose Edit Section Analysis.
5. In the window's Saved sections list, delete "Pair".
6. Press Save.

### Expected

The window goes on as a new plane, as it does after deleting a saved section of one plane (#32599). Save makes that plane and keeps it as "Section 1".

### Likely cause

Since #44411 the window remembers which plane of the saved section it was opened on (`saved_plane`). Deleting the section from the list forgets its name (`saved`) but not that plane, so Save asks the command to replace a plane of a section that does not exist. Both places are in `crates/ui-egui/src/dialogs_dense.rs` (the list) and `crates/ui-egui/src/dialogs.rs` (the command). Renaming the section in the list may run into the same refusal, which was not tried.

### What was checked

Seen on main `1afe16a641` with an open pull request merged in that leaves this part as it is. Without step 5, Save works. Not run on main alone.
