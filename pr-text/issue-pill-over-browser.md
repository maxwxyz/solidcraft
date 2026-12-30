Title: In a small window the status pill covers the Browser panel's collapse button

### What happened

The status pill in the view (Section, Isolate, an analysis) is centred between the sides of the whole view, without leaving room for the Browser panel. In a small window it lies over the panel's header and covers the button that collapses the panel. A longer pill, such as Section with its distance, also covers part of the ⋯ button beside it.

### Steps to reproduce

1. Make the window 800 x 600, with the Browser panel open at its usual place on the left.
2. Create a box.
3. Start Section Analysis on the XZ plane and confirm it.
4. Look at the Browser panel's header: the pill "Section Y · -20.00 mm" covers its right end, with the collapse button.

Expected: the pill keeps off the panel, as it keeps off the navigation bar and the axis widget.

### SolidCraft version and OS

0.77.0, built from `main` at `d926f244f0` and with the same result from the branch at `d450f5fe28`. Linux, pictures drawn on the CPU. The last release was not tried.

### Screenshots or recording

![The Section pill over the Browser panel's header in an 800 x 600 window](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/brave-lamport-8gwxv5/pr-pictures/issue-pill-over-browser.png)

### Where it comes from

`viewport_status::show` (`crates/ui-egui/src/viewport_status.rs`) takes its free area from `shell::workspace_content`, which leaves out the drawing's properties panel but not a floating panel over the view.
