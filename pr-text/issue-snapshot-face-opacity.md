Title: Snapshot: a part whose faces are transparent is drawn solid

### What happened

`solidcraft-cli snapshot` draws a see-through part as solid when the file gives the transparency per face. The app's window draws it see-through.

This is how a transparent FreeCAD part comes in by default: SolidCraft's reader puts the colour and the transparency on each face. So the picture of such a part is always solid.

### How to repeat it

1. Take a FreeCAD file with a box at 60 % transparency. `coloured_parts.FCStd` from the pull request for #44766 has one.
2. Make a picture of it with the command line program, with `reader: solidcraft` and with `reader: cadmpeg`.

| Reader | Where the transparency is kept | Picture |
|---|---|---|
| solidcraft (default) | on each face | solid |
| cadmpeg | on the body | see-through |

![Left: the blue boxes are solid. Right: they are see-through](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-snapshot-face-opacity/readers.png)

Seen with a build of e62183e8c6 (0.77.0). The same code is in main at 838ec51f49; 0.77.0 itself was not run.

### Where it comes from

In `crates/engine/src/view.rs`, the list of face colours for the picture has a face's number, colour and finish, but not its opacity. Only the body's opacity reaches the picture. The window passes each face's opacity on (`crates/ui-egui/src/viewport.rs`). The preview picture in `crates/engine/src/thumbnail.rs` builds the same list without it.

### Done when

- [ ] A part whose faces are 60 % transparent looks the same in the snapshot and in the window.
- [ ] A part with one transparent and five solid faces shows only that face see-through.
- [ ] Pictures of parts without transparent faces do not change.
