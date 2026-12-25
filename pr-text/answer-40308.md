Thanks for reading it all, and for the hint about the reparenting. It was right. The move was refused, because the step still looked for `Block (Part:2)` when the model was worked out again.

The move now takes the saved names through the new paths before that. The point keeps its body and its place, and the body is `Block (Container:1/Part:2)` in its list. The same goes for sketch links and Combine tools that name such a body, since they share the code (`follow_placements` in `crates/engine/src/cmd/sketch_project.rs`).

The test you described is `a_point_at_the_center_of_mass_stays_on_its_body_when_the_component_moves_into_another`. It moves a placement into a container and out again, with undo and redo, and compares the point before and after, also in the design opened again.

I then looked for other places where a body gets a new name in the assembly. For each one below I first saw it go wrong, and each has a test in `crates/engine/tests/unit/construct_tests.rs`:

| Commit | What went wrong | Test (`a_point_at_the_center_of_mass_…`) |
|---|---|---|
| 8e130af4d0 | The placement moves into another component, the case above | `stays_on_its_body_when_the_component_moves_into_another` |
| 8e130af4d0 | The same for the copies of a component pattern | `stays_on_a_pattern_copy_when_the_pattern_moves_into_another_component` |
| 620ae92012 | The first placement is deleted, or made independent by Combine: the point moved to another placement without a word. Now the step fails and names the missing body. | `never_moves_to_another_placement` |
| 41deb72fd8 | The features of the body move to another component | `stays_on_a_body_whose_features_move_to_another_component` |
| 41deb72fd8 | A linked design is updated after a part was moved or renamed in it, or its link mode changes | `stays_on_the_bodies_of_a_linked_design` |
| 41deb72fd8 | A linked STEP file is updated after a part was moved in it | `stays_on_a_part_that_moves_in_a_linked_step_file` |
| 41deb72fd8 | One placement is linked to another design, extracted or replaced by a link | `stays_at_its_placement_when_a_link_changes_what_is_there` |
| a51377e822 | A component has a slash in its name: a point on any further placement failed | `finds_its_body_beside_a_name_with_a_slash` |

138e2b90c0 only changes names in a cost test.

What ran at a51377e822: `cargo check --all-targets` for `solidcraft-doc`, `solidcraft-engine` and `solidcraft-ui-egui`, 459 integration and 765 library tests of the engine, 160 library tests of the document crate and 659 of the interface, all chosen by name. All passed. Two of the 459 first stopped for lack of memory beside a build, and passed when run again. The `xtask` checks and `rustfmt` passed too. The full suites and clippy are left to CI.

One case I have not tested: a design saved without the bodies of its links, whose linked file changes while the design is closed.
