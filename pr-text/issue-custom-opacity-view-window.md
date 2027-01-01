Title: Custom Opacity opens nothing in a detached view window

In a view window of its own, **Opacity › Custom Opacity** in the right-click menu does nothing. In the main window it opens a small card for the percentage.

## Steps

1. Make a box, 20 x 20 x 20 mm.
2. Duplicate the view and move the copy to its own window (`tab.view.move_to_window`).
3. In that window right-click the box and choose **Opacity**, then **Custom Opacity**.

## Expected

The Custom Opacity card opens in that window, as it does in the main window.

## What happens

No card opens in either window.

## Cause, from reading the code

Each view window has a menu state of its own, which is swapped in while that window is drawn (`Host::swap` in `crates/ui-egui/src/view_windows.rs`). The card waits in this state (`MenuState::opacity`), but only the main window calls `opacity_menu::show` (`crates/ui-egui/src/lib.rs`).

Found while fixing the same problem of **More Colors…** in #45740. There one call of `identification_menu::show` after the window's context menu is enough. For Custom Opacity this was read in the code and not run.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
