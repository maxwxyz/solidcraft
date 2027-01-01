# Review remarks on the STEP export pull request that belong to #45740

Commits: `d5b4528d51` (5115196404, 5115196388) and `8e666b67a9` (5115196443, 5115196431, 5115196416), directly on `0b44d6def6`. `main` was not merged in. Each test named here fails without its fix and passes with it.

## Answers

**5115196404** (`crates/doc/src/lineage.rs`)
Fixed, and it was wider than described: when the step right before the Combine joined, rounded or changed the tool, a pattern of the Combine also took the colour from the original tool faces; the copies now carry the exact history of the tool the Combine found beside the one their names come from, so names saved in designs stay as they are; test `copies_of_a_combine_right_after_its_tool_keep_its_colours`, for a tool just made, joined, changed and rounded, also in a saved and reopened design.

**5115196388** (`crates/doc/src/eval.rs`)
Fixed, and not only for copies: a Combine with a placed tool lost the colour of the tool's faces already without a pattern; its faces now follow the exact history of the part that is placed, while the face names stay as they were; test `a_placed_tool_and_its_copies_keep_its_colour`, for a join and a cut, with a mark on the body, its component and the Combine.

**5115196443** (`crates/ui-egui/src/viewport_status.rs`)
Fixed: the pill and the view now ask the same function whether Component Colors can show, so there is no pill under Surface Types, Escape leaves the marks alone there, and the pill is back once Surface Types is off; test `the_component_colors_pill_says_what_it_shows_and_its_close_ends_it`.

**5115196431** (`crates/ui-egui/src/lib.rs`)
Fixed: what the command chose now also goes into what Preferences puts back on Cancel and what is saved meanwhile, as for `view.quick_measure`; test `the_choice_for_unmarked_geometry_from_a_command_survives_preferences_cancel`, also where the open page already shows the same choice.

**5115196416** (`crates/engine/src/schema/inspect.rs`)
Fixed: the parameter check now refuses `null` for `keep_original` and `clear` with the same message as the command, and both may still be left out; test `the_types_read_each_key_as_the_handler_does`, which compares the check and the command for `null`, a text, a number and a list.

## Checks

| What | Result |
|---|---|
| `solidcraft-doc`, all unit tests | 3680 passed, 41 ignored |
| `solidcraft-ui-egui`, all unit tests | 14142 passed, 61 ignored, 1 failed for lack of memory (181 MiB free, the clearance check wants 256), which passes alone |
| `solidcraft-ui-egui`, all scenarios and integration tests | 390 passed, 6 ignored |
| `solidcraft-engine`, unit tests for the areas this change touches | 3207 passed, 15 ignored |
| `solidcraft-engine`, main integration test program | 3996 passed, 10 ignored, 9 failed, all in `tests/KNOWN_FAILING_TESTS` |
| Clippy with `-D warnings`, all targets: doc, engine, ui-egui, cli | clean |
| `xtask wasm` | 64 crates build |
| `rustfmt`; `xtask lists`, `i18n`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `licences`; `scripts/test-format-pending.sh` | pass |

The full runs were made before the wording of one new test in `component_color.rs` was changed for Clippy. After that, all 21 tests of that file were run again and pass.

Not run: the other unit tests inside the engine library, the full `cargo xtask ci`, Windows and macOS. The fixes were not looked at in the real window again.

## Changed lines for the PR text

All of them are already in `pr-text/45740.md`.

- **The colour stays on its faces**, first point, new last sentence: "The tool can also be a placed part."
- **The colour stays on its faces**, Pattern copies, new last sentence: "This includes a pattern of a Combine whose tool was made or changed right before it."
- **Test change**, last sentence: "One test of the history names fills in two new fields of a struct."
- **Validation**, first table: three new rows, for a Combine right after its tool, the same with a changed tool, and a placed tool.
- **Validation**, second table: commit `8e666b67a9` and the numbers of this run.
- **Validation**, below the table: the note on the Break Link test is replaced by the one on the test that ran out of memory.
