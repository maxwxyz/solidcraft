# annotation.query on the newer main: two tests expect old names, one registration is missing

For PR #39068 (`annotation.query`), not for #44980.

## What happens

Two tests fail as soon as the branch `codex/pmi-query-feature` (de70a059f5) meets the newer `main` in the base of this
branch (1b2bbe23a2):

- `a_query_by_step_finds_what_is_on_a_body_named_past_the_naming_depth`
- `a_query_for_a_body_made_anew_past_the_naming_depth_leaves_out_what_was_on_the_old_one`

Both build a design with 400 cubes and a body `Cleat` after them, and expect its faces to be named by place only
(`Cleat:face:0`). Since the format change `names-past-400-features` a body is named from its own history there, so the
face is now `F401:+z`. The branch of #39068 does not have that change yet, the base has it.

## Steps

1. Merge `codex/pmi-query-feature` into 1b2bbe23a2.
2. Run the tests of `solidcraft-engine` with the filter `past_the_naming_depth`.

Expected: both pass. Actual, on this branch: the first stops at the name (`F401:+z|F401:-y` instead of `Cleat:face:…`),
the second at "the names are the same" (`F406:+z` and `F401:+z`).

## Suggestion

On this branch the two tests now expect the names of the newer `main`. The search in a body that is named by place is
then no longer tested: a body whose own history has 400 steps is still named so (`MAX_DEPTH` in
`crates/doc/src/naming.rs`), and #39068 could take such a body for its fixture.

## The registration

The test `command_registry_requires_classified_tool_modes_and_inputs` of `solidcraft-ui-egui` also fails after the
merge: `annotation.query` has no line in `REGISTRATIONS` (`crates/ui-egui/src/tools.rs`). The branch of #39068 has none
either (checked in the file, its tests were not run on their own). This branch adds the line.
