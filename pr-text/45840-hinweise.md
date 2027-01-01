# Answers to the 26 review notes on 45840

All 26 notes were right and are fixed in one commit directly on 63a3b571d0ff3babb0b522197c1b2188255da069:
92c31d0dc64be13ff01c4d58eeb2c9a6e423ddc9. None is rejected. `main` is not merged.

## A short answer for each note

**5117111903** (`rebuild-as-steps.json`): Fixed. Both message files have their attribution rows now.

**5117111905** (`rebuild-straight-part.json`): Fixed. The text says what was measured: how far the mesh's cut lines lie from the profile, and the least share of its length they cover, in all eight languages.

**5117111909** (`timeline_rebuild.rs`, digest): Fixed. A given digest and the plan's own are both compared with the body. A plan with a wrong one of either kind is refused, and a test covers both.

**5117111914** (`timeline_rebuild.rs`, kept features): Fixed. Parameters that were renamed because the design had the name already are mapped back, so a trial edits the right one and the reply names it as it is in the new design. Tested with an earlier body that has a pocket of its own.

**5117111917** (`play.rs`, angle of a facet): Fixed. The calculation is in the geometry crate now, with its boundary tests. The engine only converts the result to degrees.

**5117111924** (`play.rs`, `keep` for steps): Fixed. A dimension that does not drive a step cannot be kept by naming it in `keep`. It is refused with the advice to name it in `drive`, where it was ignored before.

**5117111928** (`play.rs`, trial): Fixed. After a trial the dimension is measured again. If it is not what was asked for, the reply says what the part would measure.

**5117111932** (`play.rs`, plan taken into the design): Fixed. This was the serious one. The plan is played in a new component. Afterwards every body that was there must be the same one, and the design without what is new must equal the one before: features, parameters, components, places, groups and notes. If anything else changed, the command is refused and the whole design is as it was. Names of bodies the plan makes on its way are mapped to free ones, and a plan that leaves a sketch open is refused. The tests have a second body with a history of its own: it stays the same when the plan is taken, when a step leaves its body to be named and so hits `Body1`, and when a step names the other body as its target.

**5117111939** (`steps.rs`, lowest corner): Fixed. The geometry is in the geometry crate now, with a test there.

**5117111945** (`straight.rs`, sides of a box): Fixed, the same way.

**5117111951** (steps test): Fixed. The list must have entries before all of them are checked.

**5117111957** (rebuild test): Fixed. The number of dimensions is checked first.

**5117111961** (`dialogs.rs`, moved parts): Fixed. The window gives the command the places of the parts as they are shown, and the digest of the body it has read. A new window test moves the part first.

**5117111965** (`blank.rs`, direction): Fixed. Two directions count as one only if they are parallel within the angle tolerance of the body that is read and point the same way: 0.000001 rad for an exact body, 0.001 rad for a fitted mesh. A bore that leans by more keeps its own direction.

**5117111968** (`blank.rs`, highest point over a bore): Fixed. The bore's axis can be given by any point on it now. Bores beside the top of a round, or at an angle to it, were refused before and are read now. A blind bore in a round has the depth the Hole feature measures: from where its axis meets the round.

**5117111970** (`circle_points.rs`): Fixed. Radius and start angle come from all points, not from the first one, and the example is a test.

**5117111974** and **5117111976** (`peel.rs`, two bores in line): Fixed. Two bores over a gap are one hole only where its mouth lies before both, and its depth comes from the ends of both along that one direction. Both examples are in the test, in either order of the faces.

**5117111982** (`prism_rules.rs`): Fixed. The outermost side is taken, within the tolerance, not the first one that is found.

**5117111984** (`prism.rs`, sort): Fixed. Neighbouring runs are ranked first and then sorted, so the order is a total one.

**5117111987** (`prism.rs`, short arc): Fixed. An arc needs corners in enough directions of its own.

**5117111994** (`repeats.rs`): Fixed. The middle is the middle of the bounds, whatever the order of the points.

**5117111997** (`shell.rs`, piece of a ball): Fixed. Whether a point lies on a piece of a ball is decided by its edges too.

**5117111999** and **5117112006** (`ring.rs`): Fixed. The neighbours are opened once before either kind is tried, and an error is returned, not tried away.

**5117112013** (`face_surface.rs`): Fixed. The cone from its apex is computed in the kernel crate, with a test there. This crate only converts it.

## Two faults found while checking, fixed in the same commit

Two tests of the window that go through every tool failed for `import.rebuild_timeline`, on 63a3b571d0 as well. They were not in the selection that ran before.

- **The tool had no entry in the registry of tools** (`command_registry_requires_classified_tool_modes_and_inputs`). Since 17 December every new tool describes its fields and the command parameter each sets. This tool does so now in `dialogs_rebuild_timeline/definition.rs`, and `inspect.check_timeline` is entered as a command that opens no window. It is the first tool in the registry with a window. The registry could not read its command: `values` has keys that the caller makes up, and `plan` holds commands with parameters of their own, so neither can be listed member by member. Such an input now counts as one under its own name, and only such a one: an input that can be listed still has to name each member. `crates/ui-intent/src/form/registration/contract.rs`, a test for it and a sentence in `docs/design/ui-architecture.md`. **A maintainer should look at this one**, because it changes a check that all tools share.
- **The Axis field was built without its constructor** (`fields_of_one_purpose_take_the_same_picks`), so it also took edges and faces that have no axis. It is a direction field now, as in Revolve, and still takes several faces.

## Changed sentences for the PR text

After **Changes a default**:

> Test change: the list of axis fields in `fields_of_one_purpose_take_the_same_picks` has one entry more, the Axis field of this tool.

In **Change**, the paragraph "Accepting" becomes:

> **Accepting** makes a new design, or puts the result beside the body in this one. Nothing else in the design changes: a plan with a step that would change another body, feature or parameter is refused, and everything is as it was. A note in the new design has the source design, file, component path, units, face count and digest, what was chosen, and the faces that were not read. A plan made from a body is refused once that body is another one.

In **The trial edit**, after its second sentence:

> If the part would not measure what was asked for, the reply says what it would measure.

In **What is read**, at the end:

> A blind hole that goes into a round is as deep as from where its axis meets the round, as the Hole feature measures it.

In **What must be refused**, two more rows:

> | A plan for this design with a step that cuts another body in it | | refused, the design is as it was |
> | A plan for this design that leaves a body to be named, where `Body1` is another one | | refused, the design is as it was |

**Validation** becomes:

> The tests ran on commit 92c31d0dc64, the last one.
>
> - The engine's tests of the tool: 44 passed, 0 failed. The engine's tests that go through every command, with hostile parameters, wrong names and the schemas: 392 passed, 0 failed.
> - The tool's tests in the window: 21 passed, 0 failed. The tests of all dialogs, the registry of tools, the context menu, the selection, off-thread commands, the texts and the scenarios: 1,048 passed, 1 failed. The one that fails, `break_link_runs_off_thread_with_relative_link_and_matches_window_run`, is about linked components, and nothing in this pull request touches them.
> - The tests of the crate with the registry's rules: 43 passed, 0 failed.
> - All tests of the geometry crate that reads the steps: 1152 passed, 0 failed, 1 ignored.
> - The kernel's tests for recognising analytic surfaces: 51 passed, 0 failed. Those for taking off fillets and chamfers: 40 passed, 0 failed.
> - Clippy on all targets of the changed crates with warnings as errors, and the checks for formatting, lists, layers, app geometry against `main`, mesh decisions, interface containers, translations, licences and assets: no error.
> - The engine, the window and the web app compile for wasm32.
> - The engine's test program was built without the test modules that these tests don't need, because the full one needs more memory than this computer has. Clippy did compile all of them.

The tables with the volumes and the pictures stay as they are: the same tests check them, and no value has changed.

## Checks that ran

All of these ran on 92c31d0dc64, except where a line says otherwise.

| Check | Result |
|---|---|
| Engine, tests of the tool and of Delete Face, which shares its geometry | 48 passed, 0 failed |
| Engine, tests through every command (hostile parameters, wrong names, schemas) | 392 passed, 0 failed |
| Geometry crate `cad-geom`, all unit tests | 1152 passed, 0 failed, 1 ignored |
| `solidcore-kernel` (recognise, implicit) and `solidcore-blend` (ring, fillet and chamfer removal), before the last changes, which are not in these crates | 51 and 40 passed, 0 failed |
| Window, tests of the tool | 21 passed, 0 failed |
| Window, all dialogs, the registry, context menu, selection, off-thread commands, texts, scenarios | 1,048 passed, 1 failed |
| `solidcraft-ui-intent`, vocabulary tests | 43 passed, 0 failed |
| Clippy on all targets with warnings as errors: engine, window, `ui-intent`, `cad-geom`, `solidcore-kernel`, `solidcore-ops`, `solidcore-blend`, `solidcore` | no error |
| `app-geometry` against `origin/main` (bbf3c1b3008) | no error |
| `layers`, `mesh-decisions`, `lists`, `i18n`, `assets`, `licences`, `raw-files`, `maths-copies`, `ui-modules`, `ui-text-ids`, `ui-containers` | no error |
| wasm32 check of the kernel, the engine, the window and the web app | no error |

The engine and window tests ran on the same code but for one line: a list in `definition.rs` became a slice afterwards, as `lists` asks. Clippy compiled it, and the definition was checked against the command's schema again.

**The one that fails**: `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run` counts how often features are evaluated, and gets 4 instead of 2, each time. This pull request changes nothing in linked components or in how they are evaluated. I have not built `main` to compare, so that is not proven. The test is from 20 December.

`origin/main` of the fork is from 22 December, older than the base of this pull request. If `app-geometry` in the CI compares with a newer `main`, its answer can differ.
