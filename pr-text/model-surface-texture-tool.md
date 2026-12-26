<!-- Branch: claude/model-surface-texture-tool -->
<!-- Title: Annotate: a Surface Texture tool puts "Ra 0.8, ground" on a face of the model, with its symbol in the view -->

## Change

#40681 saves a surface texture on a face of the model, but only a command can add one, and the window shows nothing. A supplier who opens the design doesn't see that the sealing face must be ground to Ra 0.8.

**Annotate › GD&T** now has **Surface Text.** beside GD&T and Datum. It works as those two do: pick a face, place the symbol, fill in the panel, OK.

- **The panel holds what the record holds:** standard, parameter, upper or lower limit with its unit (µm, or µin for ASME), acceptance rule, material removal, lay, process and all around. What the record can't hold has no field.
- **Nothing is filled in silently.** The record saves an acceptance rule with each ISO limit and has no default for it, so the panel asks for one and OK waits. The panel says what is missing right under its field, and until then the symbol reads `Ra ?`.
- **No value changes its meaning.** Each standard keeps its own values while the panel is open. Switching the standard or the design's units converts nothing.
- **The symbol stands in the view** at a constant size, with a leader from its tip to the face, like a tolerance frame. A lost one is drawn in the warning colour with a ✕ at its last place, also like a frame.
- **Select, drag, edit, delete, context menu, Browser, show and hide, and undo** go the same ways as for frames and datums. The Browser row says `Ra 0.8 µm, ground`.
- **STEP:** no public practice writes a surface texture as data. A design with only surface textures now says after a STEP export how many weren't written, and the STEP options say it before.

This is step 2 of the design in #36560. Several faces, drawings and edge requirements are not part of it.

Part of #36560.

Changes a default: no

Test change: `the_annotate_tab_mirrors_the_drawings_and_its_tools_enter_annotate_mode` compared the number of GD&T tools on the model and on a drawing. The model now has a third one, so the test names the tools of both. `the_annotations_type_filter_hides_one_kind_by_its_key` also covers the new kind.

### Choices made here

| Choice | Reason |
|---|---|
| The label is "Surface Text." | It is the label the drawing's planned tool already has. Labels on the ribbon have at most 13 characters. |
| The symbol is drawn with the sheet's text and stroke painter | The painter of the frames in the view can't draw the symbol's lettering, and the same symbol can later stand on a drawing. |
| Its place (`at`) is the tip | The tip is where the leader starts and the point the symbol stands on. It stays when a longer text makes the symbol wider. |
| ASME starts with µin in a design in inches or feet, otherwise with µm | Only the start value of an empty panel. The unit is shown and saved with the value. |
| A number is written as it is saved | Rounding it would change a requirement. |

## Validation

All on commit `3f2784949d` (code head), except where another commit is named. 5 tests are new, all in existing files: 1 for the symbol, 3 for the tool, the Browser and the view, 1 for the STEP message.

| What ran | Result |
|---|---|
| Engine crate, filters `drawing_gdt`, `annotation`, `surface_texture`, `insert_step`, `schema::file`, `step_export` and two tests of `doc.open` | 108 passed, 0 failed |
| App crate, filters `annotat`, `copy_read_audit`, `model_gdt`, `joint_browser`, `pmi`, `step_export`, `placed_command`, `surface_texture`, `small_window` | 126 passed, 0 failed, 1 ignored (a measurement) |
| App crate, tests of the texts, languages, command names and icons | 221 passed, 0 failed |
| App crate, filters `context_menu`, `command_help`, `ribbon` | 258 passed, 0 failed |
| Engine crate, general tests about commands, parameters and undo, among them `hostile_params_never_panic` and `registry_is_consistent`, on `0b3eda44e6` | 70 passed, 0 failed |
| Engine integration tests, filters `coverage_tests` and `annotation`, on `0b3eda44e6` | 14 passed, 0 failed |
| Clippy for the app and engine crates with their unit tests, `-D warnings` | no warning |
| `cargo fmt --all -- --check`, `git diff --check` | clean |
| `cargo xtask lists`, `assets`, `icons`, `i18n --no-registry --check`, `ui-containers`, `skills`, `mesh-decisions`, `layers`, `app-geometry` | ok |

After `0b3eda44e6` only two files of `crates/ui-egui` changed, so the engine is the same on both commits.

What the new tests check:

- The symbol's tip is at the same point of its box for 72 combinations of parameters (ISO with one and with three, ASME), removal, lay and process, each with the all-round mark, and all strokes and text are inside the box.
- OK waits for the limit and then for the acceptance rule. Each is asked for under its own field. After OK there is one surface texture, and one undo step takes it away.
- Records of both standards come back unchanged from the panel's fields, in a design in millimetres and in one in inches. Switching the standard and back keeps the values, and what the record refuses is named in the panel.
- A drag moves the symbol on its plane as one undo step, a click opens it in its tool, its Browser row says `Ra 0.8 µm, ground`, the row's menu deletes it, and the folder's menu hides the kind.
- After a STEP export of a design with two surface textures and nothing else, the message ends with "Surface textures not written: 2." For a design without one, and for an STL, it says nothing.

In the app I also went through the whole flow by pointer and keyboard, at 1280 × 720 and at 800 × 600, with a double click on the Browser row as another way to open it. That showed that the note about a missing limit was below the visible part of the panel, so it now stands under its field.

The tests and the app were built without optimisation (`opt-level=0`) for the engine and the app crates. Built that way, the app needs a larger stack to open any design, so it was started with `RUST_MIN_STACK=16777216`.

Not run: the whole test suites, the browser build and the `i18n` check of command labels against the CLI; CI does that. Windows and macOS were not tried.

Known and left as it is: a wrong number is named in the panel and once more after OK, with Create Issue below it. The tolerance frame does the same, so a change belongs to both tools.

## Screenshots of the behavior (when observable)

The same part before and after:

| Before | After |
|---|---|
| ![The part in the view, without a symbol](images/model-surface-texture-tool-before.png) | ![The same part with the symbol Ra 0.8, ground, on its front face and its row in the Browser](images/model-surface-texture-tool-after.png) |

The flow at 1280 × 720:

| Step | |
|---|---|
| Face picked and symbol placed. The limit is missing, OK waits, the symbol reads `Ra ?`. | ![The panel asks for the limit under the Value field](images/model-surface-texture-tool-missing.png) |
| The acceptance rule has no default. | ![The open list of acceptance rules](images/model-surface-texture-tool-rule.png) |
| Complete: OK is available. | ![The filled panel and the finished symbol](images/model-surface-texture-tool-filled.png) |
| Context menu of the symbol, as for a frame. | ![Edit and Delete](images/model-surface-texture-tool-menu.png) |
| Several parameters, lay, all around, and one after ASME. | ![Three symbols on three faces](images/model-surface-texture-tool-more.png) |
| The front face was cut away: the symbol is lost, and its row in the Browser has a warning. | ![The lost symbol in the warning colour with a ✕](images/model-surface-texture-tool-lost.png) |
| STEP options of a design that has only this surface texture. | ![The note that the surface texture won't be in the file](images/model-surface-texture-tool-step.png) |

In a small window, 800 × 600:

| Panel filled in | Placed, then dragged off the ribbon |
|---|---|
| ![The panel in a small window](images/model-surface-texture-tool-small-panel.png) | ![The symbol in a small window](images/model-surface-texture-tool-small.png) |

## Integration status

Builds on #40681 (head `bd47b49bdd`, merged here) and needs it merged first. A trial merge with `main` at `d1638ba19a` has no conflicts.

#39701 changes the leaders in `model_annotations.rs` and `model_gdt.rs`. The changes there are small and use the existing functions, but whichever is merged second has to be checked again.

Part of the plan in #36560. Several faces come after #36552, drawings by reference after #36566.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx4aQo5wbvMCJvRe5kK
