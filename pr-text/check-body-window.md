Title: Inspect: Check Body shows in a window whether a body is sound, and what to look at

## Change

You import a part, and later a fillet or a cut on it fails. Is the part itself broken? Until now only scripts, AI assistants and plugins could ask, with the command `inspect.check_body`. This PR gives the command a window: **Inspect > Check Body**, in the menu of the Check section.

- Pick bodies, or none for the whole design.
- One field, **Tiny is below** (default 0.05 mm). Shorter edges and narrower faces are listed as tiny.
- The answer is one line: "Sound", "Usable, 8 notes", "2 errors", or "Not fully checked" with the reason.
- Below it is the list, errors first, in groups. A row is short ("Open edge", "0.010 × 4.00 mm"), and its tooltip has the whole sentence. A click on a row marks the face or edge and zooms to it, also where the body hides it. A ring marks what is too small to see.
- **Copy as table** copies all rows for a spreadsheet, in mm.

**Not checked is never sound.** A mesh body, a check that was canceled and a check that could not run are listed under "Not checked" with the reason. The answer is then "Not fully checked". If errors were found as well, the number of errors comes first.

**The window never waits.** The check runs on a copy of the design in the background, one body after the other. The findings of one body are listed while the next is checked. Cancel stops the check and keeps what was found, also on the body it was at. A changed design, other picks or another limit drop the old answer, and so does an import that heals its bodies after the check. While a complete answer stands, the Check button is hidden, so that the list has room.

**Nothing is repaired on its own.** Repair Part is offered only for a body the kernel's own check refuses, because that is what `body.repair` heals. It is not offered for tiny faces, open edges or crossing faces.

Small decisions, easy to change:

- The command is in the Check menu, not a new button on the ribbon, so no existing button moves.
- Bodies picked before the window opens are checked at once. With nothing picked, the check waits for the button, because a whole design can take long.
- Hidden bodies are checked too when nothing is picked. A click on a row of a hidden body shows that body as long as the row is picked. Its own visibility does not change.
- The second limit of the command, `tolerance_mm` for loose edges, has no field. The window uses its default, 0.01 mm.
- The list shows at most 200 rows. The line above it gives the total.
- A row does not change the selection, because the selection is what the window checks.

Limits:

- A body that the kernel refuses as a whole has no face or edge to mark. A click on its row shows the whole body.
- The command lists at most 200 findings per body. The table has the same limit. The numbers in the answer count all of them.
- In the browser version there is no background thread. There the page checks one body per frame and can be canceled between two bodies. The check would hold the page up, so it always waits for the **Check** button there.

Builds on [#40766, narrow faces and loose edges](https://github.com/tangency-labs/solidcraft/pull/40766).

**Fixes in the code of #40766 and #40559, found in the review here:**

- A narrow face could pass as wide. How far an edge bends away from its samples was itself read from samples, so a bulge between them was overlooked. It now comes from a bound that holds for the whole edge. A circle as wide as the limit counts only where that bound shows that no edge runs into it.
- A face could be listed as narrow although it is wide enough in one place, where its surface rises between two straight edges.
- A canceled check dropped the narrow faces and loose edges it had already found on the body it was at. It keeps them now, and `inspect.check_body` answers with them and says that it was canceled.
- A body that another kernel holds and cannot hand over was measured as an empty body. It is now listed as not checked, with the reason.

This is step 3 of [#39289, Check Body](https://github.com/tangency-labs/solidcraft/issues/39289).

Part of #39289.

Changes a default: no

Test change: the test for the order of the Inspect tab now lists Check Body in the Check section, because the command is new there. `measuring_a_body_stopped_anywhere_is_not_a_failed_measurement` from #40766 expected a canceled measurement to answer with an error alone. It now expects what was found until then, one narrow face of a sheet 0.01 mm thick after the other, and the mark that it was stopped.

## Validation

The part in the pictures is my own: a 60 x 40 x 6 mm lid with a rim, a bore and a pad 0.01 mm thick on its front. For the errors I took the bore's face out of its STEP file.

| Part | Expected | Shown |
|---|---|---|
| Lid with the face missing | the two rims of the bore are open; the pad gives 4 short edges and 4 narrow faces | "2 errors", Tiny 8, 16 faces, 38 edges |
| Lid without the pad | nothing | "Sound", 12 faces, 27 edges |
| A plain 60 x 40 x 6 mm block and its copy as a mesh | the mesh is named, no "Sound" | "Not fully checked: mesh bodies cannot be checked" |
| `tests/step-regressions/block_edge_off_its_face.step` | the kernel refuses it, Repair Part is offered | "1 error", "Not valid", Repair part |

The window has 11 tests of its own. They cover:

- a click on a row: the face or edge is marked and framed, the picks and the design stay as they are
- cancel: the findings so far stay, the other bodies are listed as not checked, never "Sound"
- nothing picked, one body picked, and other picks after an answer
- a mesh body
- a design that changes while the check runs: the worker stops, and its answer is not shown
- an import healed after the check: the answer is dropped, though the design is the same
- a hidden body shows while its row is picked and is hidden again after
- closing the window: the worker stops
- errors first, the cut at 200 rows, the copied table, and the next list starting at its top
- Repair Part: offered for the refused block, not for the part with a missing face and not for notes
- a limit the command would refuse

The review fixes have tests too. Each expected value comes from the shape by hand, and each test failed with its fix taken out again:

| Test | Expected |
|---|---|
| `a_bulge_that_no_even_sample_shows_is_not_missed` | a band 0.01 mm high between two curved edges is 0.01 mm wide, with curved trims and as a curved surface |
| `an_edge_that_sags_toward_the_circle_counts` | an opening 0.0505 mm wide whose top sags by 0.001 mm is 0.0495 mm wide |
| `a_strip_lifted_between_its_straight_edges_is_as_wide_as_there` | a strip 0.03 mm wide, lifted by 0.02 mm in one place, is 0.05 mm wide: 2 × √(0.015² + 0.02²) |
| `the_search_stops_where_it_is_cancelled` | a whole ball, a face without a boundary, answers canceled |
| `check_body_cancelled_keeps_what_it_found` | canceled at any point, the 8 findings of the block with the pad are there one after the other |
| `check_body_never_calls_a_body_sound_that_its_kernel_cannot_give` and `a_check_of_a_body_whose_record_cannot_be_made_is_refused_with_why` | such a body is listed as not checked, with the reason |

On 7dcb9b7cb6, with `main` at a5359371b8 merged in:

- `solidcraft-ui-egui`: the 11 tests of the window passed, three runs in a row
- `solidcraft-ui-egui`: 1863 tests around it (dialogs, tool form, ribbon, command help, interference, canvas, texts) passed, 4 are ignored
- `solidcraft-engine`: 673 tests (`check_body`, `measuring_a_body`, `schema`, `contract`, `hostile`, `ribbon`, `cancel`) passed
- `solidcraft-kernel-solidcore`: 86 tests (`topology`, `validity`, `curvature_comb`, `smlib_sweeps`) passed
- `solidcore-kernel`: 99 tests (`eval::bend`, `eval::query`, `eval::outline`, `eval::collapse`) passed; `solidcore-ops`: 58 tests (`measure`) passed
- clippy with `-D warnings` on `solidcraft-kernel-api`, `solidcraft-kernel`, `solidcraft-kernel-solidcore`, `solidcraft-engine`, `solidcraft-ui-intent`, `solidcraft-look`, `solidcore-kernel` and `solidcore-ops` with all targets, and on `solidcraft-ui-egui` with its library tests: no findings
- the check for panics in solidcore: passed

On 52a651c380, the last commit, with [#40766](https://github.com/tangency-labs/solidcraft/pull/40766) at 4357cc11f1 and `main` at d0cf8a62cd merged in. The code of this PR is the same on both commits:

- `solidcraft-ui-egui`: 43 tests (`check_body`, `control_job`) passed and 2 are ignored, three runs in a row; the 1863 tests around the window passed again, 4 are ignored
- clippy with `-D warnings` on `solidcraft-ui-egui` with all targets: no findings
- the browser version compiles
- formatting of both workspaces, and the repository's checks of lists, assets, icons, text ids, UI containers, skills, layers, app geometry, mesh decisions, copied maths and raw files: passed

Before the merges I ran 275 of the kernel cases with a body check added and compared the replies with those of e2a1a45894, the commit of #40766 before the review fixes: 267 are identical, 8 differ by less than 0.000001 in a number.

The pictures and the check of the translations used an app and a command line program built from 4a1f688cd4. No text and no part of the window's layout changed after that. The table at the top of this section is from that build too.

Not run: the whole test suite, the engine and kernel tests on the last commit, and the window in a real browser. The pictures are from Linux, drawn without a graphics card on a virtual screen.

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

Built on 4357cc11f1, the newest commit of [#40766](https://github.com/tangency-labs/solidcraft/pull/40766), which has [#40559](https://github.com/tangency-labs/solidcraft/pull/40559) and `main` at d0cf8a62cd in it. In the guide both new parts stay: following a reference under Section Analysis, then checking a body.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
