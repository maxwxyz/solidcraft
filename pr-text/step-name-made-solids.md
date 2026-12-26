STEP import: say which solids are left out when a file gives them as a Boolean tree, a swept profile or a basic shape

Part of #40824 (step 1, naming them)

Builds on #40678, which says after a STEP import what else the file holds that was not used. This branch contains its commits up to 5c0556a2d9 and one more for it, 6ebe073c71.

## Change

A STEP file usually holds a solid as its finished faces and edges. Some files describe it by how it is made instead: a block minus a cylinder, a profile moved along a line, a disk swept along a curve for a wire. SolidCraft can't read such solids yet, and it did not say so. Beside a normal body the second solid was missing without a word, and a file with nothing else was refused with "the file has no solids", which is wrong.

Now the import names them.

| File | Before | Now |
|---|---|---|
| Only a block minus a cylinder, as a Boolean tree | `STEP import: no bodies (the file has no solids)` | `STEP import: no bodies (the file has 1 solid given as a Boolean tree, which SolidCraft can't read yet)` |
| Only a wire, as a disk swept along a line | `STEP import: no bodies (the file has no solids)` | `STEP import: no bodies (the file has 1 solid given as a swept profile, which SolidCraft can't read yet)` |
| A normal box and the Boolean tree beside it | the box comes in, the reply says nothing of the tree | the box comes in, and the reply's `not_used` names the tree |

The reply of `file.insert_step` for the third file:

```json
"not_used": [{"kind": "constructed_solid", "name": "solids given by how they are made", "count": 1, "records": ["BOOLEAN_RESULT"]}]
```

The command line prints `note: not used from the file: solids given by how they are made (1)`. The window shows the same on the status line and the record names in Messages, as #40678 does for the other kinds.

Three kinds are new in `not_used`:

- **Solids given by how they are made** (`constructed_solid`): basic shapes such as `BLOCK` or `RIGHT_CIRCULAR_CYLINDER`, swept profiles, Boolean trees, copies, half spaces and the rare ones such as `ELLIPSOID`.
- **Surfaces of unsupported kinds** (`unsupported_surface`): `CURVE_BOUNDED_SURFACE`, `RECTANGULAR_COMPOSITE_SURFACE` and the two locally refined spline surfaces, where no face lies on them. With a face on it such a surface already has a warning, which stays as it is, also when the file's shape lists the surface too. A surface that is another one trimmed, offset or copied is followed to that one.
- **Volumes for analysis** (`analysis_volume`): `B_SPLINE_VOLUME`, `BLOCK_VOLUME` and the others.

**A tree is one solid.** What a solid is made of belongs to it and is not counted again: the block, the cylinder and the cut are one solid. The profile of an extrusion is not counted as a surface either. A solid that a copy is made of counts beside the copy when the file's shape lists both. The steps of a construction history do not count, as the file has their result as a body, unless the file's shape lists the step itself.

**Hostile files.** References are followed without recursion and each record once. A tree of 100,000 steps and one that contains itself both count as one solid and end with the same message. Trees that contain each other count as one, whatever their numbers are.

**Decisions to look at**

- One kind for all solids in the note, and the exact form (Boolean tree, swept profile, basic shape, copy, half space) in the refusal. In the note the record names tell the form.
- The new solids and surfaces come first in the list, as missing geometry matters more than the other kinds and the status line names only four.
- When a file also has a body that failed, the refusal gives that reason first and then the solids. When it has free curves too, it names both. These shapes go before a general warning, for example one about an unknown schema.

**Not in this change:** nothing is built from these records. 2D areas and Boolean trees of them, the solids of a construction history (`SOLID_WITH_HOLE` and the like) and other loose surfaces, such as a plane in a geometric set, are still passed over without a word.

Changes a default: no

Test change: the test of the status line in `crates/ui-egui/src/toolbar.rs` (`header_report_tests`), new in #40678, goes through every kind the note can name; there are three more now, so it expects 17 instead of 14, with the two that come first at the start of the line. #40678 itself changes one line of an existing test: the one that damages a kept import writes the format id `SCSTEPI5` instead of `SCSTEPI4`, as a kept import now holds this list too and an older one is read again.

## Validation

On 347006f7ab, the head of this change:

- Kernel tests `step_in`: 359 passed, 6 ignored. Four of the tests are new here, for the counting, the refusal, the surfaces and a tree beside a body, and two are new in 6ebe073c71. The cases added after the review fail without the fixes.
- Clippy for `solidcraft-kernel-solidcore`, all targets, with `-D warnings`: clean.

On c92c632b87, before the fixes after the review, which change only what the kernel counts: engine tests `insert_step`, 14 passed, one of them new, and the window as shown below.

On 46e3c1ede4, before 70650b7262 of #40678 was merged in, which only changes how the count looks up ISO's record names and lists one more placement record as read:

- Command line on three small files: only the Boolean tree and only the swept disk are refused with the messages in the table, and the box with the tree beside it imports one body, `Box`, with no warning and `not_used` as shown above. The "Before" column was run the same way on 7b48b2d5ac.
- The 115 STEP files in the repository through `file.insert_step`: every reply is identical to the one on 7b48b2d5ac, so no ordinary file gets a new note.
- A surface bounded by curves in a geometric set gives `unsupported_surface` 1, the same surface with a face on it keeps its warning and adds nothing, and a `BLOCK_VOLUME` gives `analysis_volume` 1.
- Engine tests `schema::`: 412 passed.
- Clippy for `solidcraft-kernel-api` and `solidcraft-engine`, all targets, with `-D warnings`: clean.
- `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `skills`, `ui-text-ids`, `ui-containers`, `i18n` and `assets`: passed.

On e02edd838a, before all merges, which touched no window code: `solidcraft-ui-egui` tests `toolbar` (235 passed, 1 ignored) and `i18n` (156 passed), and a tree of 100,000 steps (212 ms) and one that contains itself (21 ms), both refused with the message.

**One test fails when the engine tests named `step` run in one process** on 46e3c1ede4 (421 passed, 1 failed, 1 ignored; four runs of four): `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`. It passes alone (15 of 15) and with one thread. It fails beside `a_step_file_opens_at_once_when_the_session_does_not_wait_or_is_stopped` (8 of 8), which holds the import checks of the whole process open and clears the shared cache of recent reads. This change touches neither test nor that hold, and the test's STEP file has none of the records counted here. The run was not repeated without this change. CI runs each test in its own process, where the two can't meet.

Not run: the whole `cargo xtask ci`, the whole engine suite, the command line and MCP test suites, the stub kernel build and the browser build.

## Screenshots of the behavior (when observable)

From the window built on c92c632b87. The files are written by hand for this change.

A box that comes in, with a Boolean tree, a loose surface bounded by curves and a volume for analysis beside it, and Messages open. 1280 × 720:

![A box is imported, and the note and Messages name the solid, the surface and the volume that were not used](https://raw.githubusercontent.com/maxwxyz/solidcraft/32c8edf64482a41edddca1520cb6fc5d945326c3/pr-text/images/import-names-unread-solids-1280.png)

The same in a window of 900 × 600:

![The same import in a small window](https://raw.githubusercontent.com/maxwxyz/solidcraft/32c8edf64482a41edddca1520cb6fc5d945326c3/pr-text/images/import-names-unread-solids-900.png)

A file with only the Boolean tree. 1280 × 720:

![The import is refused and says that the file has 1 solid given as a Boolean tree](https://raw.githubusercontent.com/maxwxyz/solidcraft/32c8edf64482a41edddca1520cb6fc5d945326c3/pr-text/images/refusal-names-boolean-tree-1280.png)

## Integration status

Needs #40678 first. The branch starts at db3f00a035 of it and has 70650b7262 and 6ebe073c71 merged in. The second is its head 5c0556a2d9 with one more commit, for two review hints on how text notes and callouts are counted, and belongs on #40678. The conflicts were in `not_used.rs`, `not_used_tests.rs`, `insert_step.rs` and `docs/step-import.md`; both sides are kept. `main` was not merged in separately.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7Fvea3XaPrUu3WcBu
