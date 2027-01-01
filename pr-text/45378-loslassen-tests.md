# Tests for letting go past the face, PR 45378

**Verdict: yes, this can go into the pull request as it is.**

**Tested commit:** `50b0e723fb8978e141f6768ed69fb4aa753a845c` on `claude/pruefung-45378-loslassen`, one commit on `22f11f875d`. Author and committer have the noreply address. Nothing was changed or pushed there.

## Numbers

| Check | Result |
|---|---|
| ui-egui `helix_turn_`, with `helix_turn_can_pick_up_the_last_valid_end_after_releasing_past_the_face` | 8 passed |
| ui-egui `coil_turn_` | 3 passed |
| My four proofs from the last report | 4 passed |
| Six new proofs (below) | 6 passed |
| All tests of `dialogs_helix` and `place_gizmo`, with the proofs in them | 198 passed |
| Clippy `--all-targets -D warnings`, ui-egui | clean |
| `cargo xtask` lists, layers, app-geometry, fmt | pass |

`app-geometry` still gives the warning on `gizmo.rs:axis_angle` that it gave before this commit.

Not run: the full `cargo xtask ci`, the other tests of ui-egui, the wasm build, the app itself, macOS and Windows. cad-geom was not run again, as the commit does not touch it.

## What was checked

The proofs are in `pr-text/45378-loslassen-nachweis.patch`, which applies to the tested commit. The helix is on a 40 mm bar at 60 mm pitch, so 240 degrees is the last angle that fits.

- **Letting go:** `proof_let_go_past_the_face` now prints `[true, true, true]`. The field reads 270 degrees and the preview still refuses. The start is at 0 degrees. Pulled in small steps, the end stays at the last step before 240. Pulled in one move from 180, it stays at 180.
- **Undo in the dialog:** the field and the handle are back at 180, and after a pull to 90 and then past the face, back at 90. The same with the end on a parameter.
- **Cancel:** no handle is left. A new dialog has its handle at its own angle. A new dialog that starts with 270 degrees shows none.
- **Pitch:** at 80 mm, 270 degrees still do not fit, and no old place is shown. At 40 mm they fit, and the handle is at 270.
- **Height:** the same with the bar at 20 mm (none shown) and at 50 mm (handle at 270), changed while the dialog is open.
- **The other handles after letting go:** taking hold of one without pulling changes no field. Pulling the start to 90 leaves the end's field at 270. Pulling both by 90 gives 90 and 360, so the shown place never gets into a field.
- **Coil:** it does not use this code. It has no face to run past, and its handle is worked out from the field each time. `proof_coil_turn_handle_is_where_the_field_says` checks it after pulls, Undo, another pitch and diameter, Cancel and a new dialog.

## Counter-checks

- **Without the fix** (`helix_turn.rs` from `22f11f875d`): the new test of the commit, `proof_let_go_past_the_face` and the five new proofs for the helix fail, because the handles are gone.
- **With a stale place built in on purpose** (the last place kept when pitch, height or dialog change): the proofs for pitch, height and Cancel fail. So they would notice an old place.

## Remark, no reason to wait

If the angle does not fit and the pitch or height is then changed to another value at which it does not fit either, no handle is shown until an angle that fits is typed. That is right, since no place is known to fit there.
