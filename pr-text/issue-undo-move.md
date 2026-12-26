Title: Move/Copy: Undo after editing a move also rolls History back to before the move

**Reproduced on:** SolidCraft 0.73.0, built from source from `main` at d3f0f86edc, Ubuntu 24.04 (Linux x86_64) with software rendering. It happens every time (3 of 3 runs).

### What happened

I change the distance of a move that is already in History and click OK. One Undo should put the old distance back. It does, but it also leaves the History marker in front of the move. The move and every feature after it are rolled back, so the part jumps to where it was before the move and loses everything made later. It looks as if Undo had deleted that work.

### Steps to reproduce

All sizes are in mm. Start with an empty design.

1. **Model > Create > Box**: Length 40, Width 30, Height 20, then OK.
2. **Move / Copy**: click the box, X Distance 5, then OK.
3. **Shell**: click the top face, Thickness 2, then OK.
4. Double-click **Move1** in History, change X Distance from 5 to 15, then OK.
5. Press Ctrl+Z once.

| After step | History marker stands | Body1 in X | Volume |
| --- | --- | --- | --- |
| 3 | at the end, after Shell1 | 5 to 45 | 7,152 mm³ |
| 4 | at the end, after Shell1 | 15 to 55 | 7,152 mm³ |
| 5, expected | at the end, after Shell1 | 5 to 45 | 7,152 mm³ |
| 5, actual | **between Box1 and Move1** | **0 to 40** | **24,000 mm³** |

After step 5, Move1 and Shell1 are greyed out in History and the model shows the solid box where it was first made.

The Shell only makes it easier to see. With just the box and the move, the box jumps to X 0 to 40 in the same way.

### What puts it right

- **Redo** (Ctrl+Shift+Z) brings back the edited state: X 15 to 55, 7,152 mm³, marker at the end. The next Undo rolls History back again, so the old distance cannot be reached this way.
- **Dragging the History marker to the end** gives the state Undo should have given: X 5 to 45, 7,152 mm³. After that, Redo has nothing left, so the edit to 15 is gone.
- **A second Undo** goes one step too far: it also takes the Shell away.

### Other tools

I looked for other windows that run several commands on OK, and tried these on the same build:

| Edited in History | Commands on OK | After Undo |
| --- | --- | --- |
| Move/Copy, distance | 1 | marker in front of the move (this bug) |
| Move/Copy, distance and Name | 2 | marker in front of the move (this bug), one Undo for both |
| Shell, Thickness | 1 | right, marker at the end |
| Shell, Thickness and Name | 2 | marker right. It takes two Undos: the first one takes back only the name |
| A folder with two holes, Depth of all holes | 2 | marker right. It takes two Undos, one for each hole |

Going by the code, Move/Copy is the only feature window that is affected. Align, Split Face and the sketch tool Move/Copy also join their commands into one Undo step, but only when they make something new. No editor has rolled History back at that point. An Align feature has no edit window ("Align: nothing to edit").

### Where it is in the code

- Editing a feature rolls History back to it while the window is open. On OK, `compute_commands_under` in `crates/engine/src/lib.rs` first puts the marker back where it was and then runs the commands of the window.
- For Move/Copy, `adopt_dialog` in `crates/ui-egui/src/dialogs.rs` (line 1303) then calls `coalesce_undo`, so that a move and the captured position are one Undo step. It does so for an edit too, even with a single command.
- `coalesce_undo` in `crates/engine/src/lib.rs` (line 1612) replaces the Undo step with a copy of the session the window worked on (`Snapshot::of(&self.source, label)`). In an edit, that session is the one rolled back to the move. So Undo returns to the rolled back History.

Undo steps that are not joined are taken after the marker was put back. That is why the other tools are right.

### Screenshots

After step 4, OK on the edited move: `issue-undo-move-after-ok.png`

After step 5, one Undo: `issue-undo-move-after-undo.png`

🤖 Generated with [Claude Code](https://claude.com/claude-code)
