Title: Inspect: Check Body shows in a window whether a body is sound, and what to look at

## Change

You import a part, and later a fillet or a cut on it fails. Is the part itself broken? Until now only scripts, AI assistants and plugins could ask, with the command `inspect.check_body`. This PR gives the command a window: **Inspect > Check Body**, in the menu of the Check section.

- Pick bodies, or none for the whole design.
- One field, **Tiny is below** (default 0.05 mm). Shorter edges and narrower faces are listed as tiny.
- The answer is one line: "Sound", "Usable, 8 notes", "2 errors", or "Not fully checked" with the reason.
- Below it is the list, errors first, in groups. A row is short ("Open edge", "0.010 × 4.00 mm"), and its tooltip has the whole sentence. A click on a row marks the face or edge and zooms to it, also where the body hides it. A ring marks what is too small to see.
- **Copy as table** copies all rows for a spreadsheet, in mm.

**Not checked is never sound.** A mesh body, a check that was canceled and a check that could not run are listed under "Not checked" with the reason. The answer is then "Not fully checked". If errors were found as well, the number of errors comes first.

**The window never waits.** The check runs on a copy of the design in the background, one body after the other. The findings of one body are listed while the next is checked. Cancel stops the check and keeps what was found. A changed design, other picks or another limit drop the old answer. While a complete answer stands, the Check button is hidden, so that the list has room.

**Nothing is repaired on its own.** Repair Part is offered only for a body the kernel's own check refuses, because that is what `body.repair` heals. It is not offered for tiny faces, open edges or crossing faces.

Small decisions, easy to change:

- The command is in the Check menu, not a new button on the ribbon, so no existing button moves.
- Bodies picked before the window opens are checked at once. With nothing picked, the check waits for the button, because a whole design can take long.
- Hidden bodies are checked too when nothing is picked.
- The second limit of the command, `tolerance_mm` for loose edges, has no field. The window uses its default, 0.01 mm.
- The list shows at most 200 rows. The line above it gives the total.
- A row does not change the selection, because the selection is what the window checks.

Limits:

- A body that the kernel refuses as a whole has no face or edge to mark. A click on its row shows the whole body.
- The command lists at most 200 findings per body. The table has the same limit. The numbers in the answer count all of them.
- In the browser version there is no background thread. There the page checks one body per frame and can be canceled between two bodies.

Builds on [#40766, narrow faces and loose edges](https://github.com/tangency-labs/solidcraft/pull/40766).

This is step 3 of [#39289, Check Body](https://github.com/tangency-labs/solidcraft/issues/39289).

Part of #39289.

Changes a default: no

Test change: the test for the order of the Inspect tab now lists Check Body in the Check section, because the command is new there. No other existing test changed.

## Validation

The part in the pictures is my own: a 60 x 40 x 6 mm lid with a rim, a bore and a pad 0.01 mm thick on its front. For the errors I took the bore's face out of its STEP file.

| Part | Expected | Shown |
|---|---|---|
| Lid with the face missing | the two rims of the bore are open; the pad gives 4 short edges and 4 narrow faces | "2 errors", Tiny 8, 16 faces, 38 edges |
| Lid without the pad | nothing | "Sound", 12 faces, 27 edges |
| A plain 60 x 40 x 6 mm block and its copy as a mesh | the mesh is named, no "Sound" | "Not fully checked: mesh bodies cannot be checked" |
| `tests/step-regressions/block_edge_off_its_face.step` | the kernel refuses it, Repair Part is offered | "1 error", "Not valid", Repair part |

The window has 9 tests of its own. They cover:

- a click on a row: the face or edge is marked and framed, the picks and the design stay as they are
- cancel: the findings so far stay, the other bodies are listed as not checked, never "Sound"
- nothing picked, one body picked, and other picks after an answer
- a mesh body
- a design that changes while the check runs: the worker stops, and its answer is not shown
- closing the window: the worker stops
- errors first, the cut at 200 rows, the copied table, and the next list starting at its top
- Repair Part: offered for the refused block, not for the part with a missing face and not for notes
- a limit the command would refuse

All of these ran on 52f6e8d044, the last code commit:

- `solidcraft-ui-egui`: the 9 tests of the window passed, three runs in a row
- `solidcraft-ui-egui`: 1863 tests around it (dialogs, tool form, ribbon, command help, interference, canvas, texts) passed, 4 are ignored
- `solidcraft-engine`: 582 tests (`check_body`, `measuring_a_body`, `schema`, `contract`, `hostile`, `ribbon`) passed
- clippy with `-D warnings` on `solidcraft-engine`, `solidcraft-ui-intent` and `solidcraft-look` with all targets, and on `solidcraft-ui-egui` with its library tests: no findings
- the browser version compiles: `cargo check --target wasm32-unknown-unknown -p solidcraft-web -p solidcraft-ui-egui`
- `cargo fmt --check`, `git diff --check`, and `cargo xtask lists`, `assets`, `icons`, `ui-text-ids`, `ui-containers`, `skills`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies` and `raw-files`: passed

The pictures and `cargo xtask i18n --check` used an app and a command line program built from 4a1f688cd4. After that commit only a test and the guide changed.

Not run: the whole test suite, and the window in a real browser. The pictures are from Linux, drawn without a graphics card on a virtual screen.

## Screenshots of the behavior (when observable)

**Before**, 1280 x 720. The Check menu has no way to ask whether a body is sound.

![The Check menu without Check Body](check-body-window-01-before-menu.png)

**After**, the whole flow in 1280 x 720:

1. Inspect > Check > Check Body.

![The Check menu with Check Body](check-body-window-02-after-menu.png)

2. The window. Nothing is picked, so the whole design is checked.

![The Check Body window with the Check button](check-body-window-03-window.png)

3. The answer: "2 errors", errors first in the list.

![The answer with the list](check-body-window-04-answer.png)

4. A click on an error marks the open edge and zooms to it.

![The open rim of the bore is marked](check-body-window-05-error-row.png)

5. A click on a narrow face, 0.010 × 4.00 mm.

![The narrow face is marked](check-body-window-06-narrow-face-row.png)

6. An edge 0.01 mm long is too small to see, so a ring marks it.

![A ring around the short edge](check-body-window-07-short-edge-ring.png)

7. Copy as table.

![The message that the table was copied](check-body-window-08-copied.png)

**A sound body**

![The answer Sound](check-body-window-09-sound.png)

**A mesh body in the design**

![The answer Not fully checked with the reason](check-body-window-10-not-fully-checked.png)

**A body that Repair Part is made for**

![Repair part under the list](check-body-window-11-repair-part.png)

**Dark theme**

![The answer in the dark theme](check-body-window-12-dark-answer.png)

![Sound in the dark theme](check-body-window-13-dark-sound.png)

**Small window**, 800 x 600. The list and the window scroll.

![The menu in a small window](check-body-window-14-small-menu.png)

![The answer in a small window](check-body-window-15-small-answer.png)

![A marked edge in a small window](check-body-window-16-small-error-row.png)

![Copy as table in a small window](check-body-window-17-small-copied.png)

## Integration status

Built on e2a1a45894, the newest code commit of [#40766](https://github.com/tangency-labs/solidcraft/pull/40766), which is merged in. The checks above ran on that state.

`main` at 7c31f28503 merges without a conflict. I tried only the merge. Nothing was compiled or tested on the merged state.
