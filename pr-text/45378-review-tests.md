# Review tests for PR 45378 (#45374, angle handles on Helix and Coil)

**Tested commit:** `22f11f875d6ff29f0a4abdbf978527046682bcd9` on `claude/pruefung-45378-review-0101`. Nothing was changed or pushed there.

**Result:** all tests pass and both cases asked about work. There is one small finding in the behaviour and one in the history of the branch.

## Numbers

| Check | Result |
|---|---|
| ui-egui `helix_turn_` | 7 passed |
| ui-egui `coil_turn_` | 3 passed |
| cad-geom `a_coils_wire_` | 2 passed |
| cad-geom, all library tests | 1320 passed, 1 ignored |
| Own proofs in ui-egui (below) | 4 passed |
| Clippy `--all-targets -D warnings`, ui-egui and cad-geom | clean |
| `cargo xtask` lists, layers, app-geometry, fmt | pass |

`app-geometry` still warns that the line for `crates/ui-egui/src/gizmo.rs:axis_angle` in its list is stale. This change does not touch that file.

Not run: the full `cargo xtask ci`, the other tests of ui-egui, the wasm build of this commit, the app itself, macOS and Windows.

## The two cases

The commit has a test for each. They cover one position each, so I wrote further ones. They are in `pr-text/45378-review-nachweis.patch`, which applies to the tested commit, and are not meant for the pull request as they are.

**Past the end of the face and back, 40 mm high at 60 mm pitch.** 40 / 60 of a turn is 240 degrees, so that is the last angle on the face.
- `proof_past_the_face_and_back_in_one_pull` pulls the end from 180 over 200, 235, 270, 300 and 330 degrees and back over 300, 250 and 210 to 180, in one pull. The field follows at each place, and the handle stays. The preview is accepted up to 240 degrees and refused beyond. After letting go at 180, all three handles are there, and OK stores 0 and 180 degrees at 60 mm.

**An angle that hangs on the other one (the major note).**
- `proof_a_linked_end_goes_along_while_the_start_is_pulled`: the start is `phase`, the end `phase + 90 deg`, and once more a second parameter `lead` = `phase + 45 deg`. At 60, 100, 150 and 75 degrees in one pull, preview and OK both send the end at the start plus 90 or 45 degrees. The formula stays in the field, and the parameter changes only with OK. One Undo takes back the helix and the parameter.
- `proof_a_linked_start_goes_along_while_the_end_is_pulled`: the other way round, with the start at `phase * 2`.

**These tests need the fix.** With `helix_turn.rs` and `dialogs.rs` from the commit before, both tests of the commit and all four proofs fail. The linked end then stays at 120 degrees while the start is at 90, and the handle goes away at 270.

## Findings

1. **Small: let go past the face, all three handles are gone.** With the same helix, pull the end to 270 degrees and let go. No handle is shown any more, so the angle cannot be pulled back. Typing an angle that fits brings them back. `proof_let_go_past_the_face` shows it (it prints `[false, false, false]`). A comment in the code says that the last valid place is kept for the pull alone, so this looks intended. It was the same before this commit. Keeping the handles at the last valid place until the value fits again would let people correct it where they made the mistake.
2. **Author and committer:** `22f11f875d`, `16d44b7f6a` and `754b95b61d` have the noreply address in both fields. The claim commit below them, `4d13d3815f`, has another address, not the noreply one, in both fields. It is part of the branch.
