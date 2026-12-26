## Change

Whoever checks an assembly for clashes every few days gets the whole list again each time, and has to remember which clashes are meant and which are new. After this change the design remembers it. You decide on a pair of parts once (`accepted`, `to_fix` or `open`, with a reason), save the check, and the next check says of each pair what became of it: `new`, `changed`, `open`, `to_fix`, `accepted`, `fixed` or `not_checked`.

This is the first step of [keep decisions on clashes and show what changed since the last check](https://github.com/tangency-labs/solidcraft/issues/39281): the data and the commands. There is no window for it yet.

Part of #39281.

Changes a default: no

Test change: `inspect.clearance` takes one more optional parameter, so the schema test's list of its parameters names `review`, and the reply that test builds by hand has the new, empty field. No expected value changed.

**The case that went unnoticed.** A plate of 60 × 40 × 10 mm and a 10 mm cube share 500 mm³, accepted as "press fit". Slide the cube 5 mm along the plate and they share 500 mm³ again, so the check still listed the pair as intended and nothing said that the parts had moved. Now the pair is `changed`, moved by 5.00 mm, with the old decision and reason in view, until somebody decides on it again.

**Commands**

- `assembly.clash_review.set`: decide on a pair. Accepted is the same as today's **Mark intended** and is saved in the same place, so contacts marked in older designs are accepted pairs, and the `assembly.intended_contact` commands work as before.
- `assembly.clash_review.save_check`: check the design and save what is found.
- `assembly.clash_review.list`: every decision, and the settings of the saved check.
- `inspect.clearance` with `review: true`: the same check, each pair with its state, and a summary with the counts and the fixed and unchecked pairs. Without `review` the reply is the one of today. The check only reads.

`set` and `save_check` are one undo step each.

**When is a pair changed?** When the shared volume or the gap differs by more than 1 % and by more than the check's own `min_volume` or `tolerance`, when the overlap is at another place of one of the parts, or when the parts moved against each other, both by more than 0.1 mm. Two parts that move together have not changed, and neither has a shaft that turned in its bearing.

**When is a pair fixed?** Only when this check measured it clear, looking at least as closely as the one that found it, or when one of the two parts is gone (the row names it). A suppressed part, a failed feature, another configuration, a smaller clearance, a pair left out of the call and a check that was stopped all give `not_checked`, with the reason.

**Finding the parts again.** By the feature that made the body and the place of the component, as review markups do. A renamed part keeps its decision. Two copies of a part have separate decisions, also when the first copy is deleted and its name passes to the second.

**The file.** The design gets one new, optional record (`crates/doc/src/format/pending/clash-review.rs`). A design without decisions or a saved check is written as before.

**Left out, on purpose**

- When a check was saved and by whom. A design file holds no time and no user name today. The issue shows "the check of 12 Dec", so this needs a decision (question 4).
- Where an accepted overlap is now: `intended` lists its volume without its centre, as today. The review gives the old centre and the distance.
- The grouped list in the Interference window, and a markup made from a finding: steps 3 and 4 of the issue.

### Questions for maintainers

1. **Names.** `assembly.clash_review.set`, `.save_check` and `.list`, and `review: true` on `inspect.clearance`. I suggest keeping them: they sit beside `assembly.intended_contact` and say what they do.
2. **One record or two?** Accepted pairs stay in the intended contacts, the other decisions and the saved check are a record of their own. I suggest this split: there is one place for each decision, and an older version never takes a pair that is to be fixed for an intended one.
3. **In the design or beside it?** In the design, decisions follow undo, copies and version control. Review markups are kept beside it, so a reviewer needs no write access. I suggest the design.
4. **Time and author of a saved check.** I suggest that the window passes the time in when it calls `save_check`, so that scripts still give the same file each time.
5. **The limits for "changed"** (1 % and 0.1 mm) are fixed. I suggest leaving them until someone needs others. A turned shaft counts as unchanged. Is that right for you?
6. **The word `changed`.** The issue's example shows `"state": "accepted"` together with `"change": "moved"`. Here the state is `changed` and the old decision is in `decision`, so a script only has to look at one field.

## Validation

All of this ran on Linux at `9ee6a94097`, the last commit that changes code.

New tests, all passing:

- The example of the issue with its numbers: 500 mm³ before and after, `changed`, moved by 5.00 mm.
- One test that takes a pair through every state, and others for a changed gap, a shaft that turns, and a finding that was not measured (it is never `fixed`).
- Saving and opening again, undo and redo, renamed and deleted parts, two copies of one part, and wrong or damaged input. A refused call leaves the design as it was.
- The answers match their schemas, and a check without `review` gives the reply of before.

Existing tests:

- `solidcraft-doc` (saving, opening, contacts, renaming, joints): 464 passed.
- `solidcraft-engine`, the parts around this change: 2,307 of 2,331 passed in one go and 24 failed. The integration tests of the commands and schemas: 2,164 of 2,197 passed and 33 failed. A build was running beside them. 54 of the 57 failures say "not enough available memory" and come from the memory guard of the clearance check. With free memory these 54 and two of the other three passed. The last one, `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`, fails when many tests share one process and passes alone, 3 of 3 times. CI runs each test in a process of its own.
- `hostile_params_never_panic`: passed.

Checks: formatting, Clippy with `-D warnings` for `solidcraft-doc`, `solidcraft-engine` and `solidcraft-ui-egui` with all their tests, `cargo xtask wasm` (61 crates), `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `lists`, `skills`, `i18n`, `ui-text-ids`, `raw-files`, `licences`, `assets`, `icons`, `ui-containers`, `ui-modules`, `package-includes`, `kernel-cases --coverage`, the panic site check of solidcore and `scripts/test-format-pending.sh`: all passed. `cargo xtask shared` was stopped after 25 minutes without a result.

Time: with 600 boxes in a row and 599 overlaps, the first check took 2.0 s. After that, a check takes 4 to 9 ms without `review` and 10 to 18 ms with it (five of each, on 4 cores).

Not run: the tests of the user interface (they compile; one list in `copy_read_audit_tests.rs` got a line), the whole test suite, macOS and Windows, and opening a reviewed design with an older release. From the code, an older release keeps the new record when it saves (`crates/doc/src/newer_file.rs`).

## Screenshots of the behavior (when observable)

There is no window to show yet. This is a real run of the command line program at `9ee6a94097`, with the example above.

```text
$ solidcraft-cli exec --in a.sc --save b.sc assembly.clash_review.set '{"a": "Clash", "b": "Plate", "state": "accepted", "reason": "press fit"}'
$ solidcraft-cli exec --in b.sc --save c.sc assembly.clash_review.save_check '{"clearance": 0.5}'
$ solidcraft-cli exec --in c.sc --save d.sc solid.move '{"bodies": ["Clash"], "translate": [-5, 0, 0]}'
$ solidcraft-cli exec --in d.sc inspect.clearance '{"review": true}'
```

The answer to the last call (the fields that did not change are left out here):

```json
{
  "intended": [{
    "a": "Plate", "b": "Clash", "volume_mm3": 500.0, "reason": "press fit",
    "review": {
      "state": "changed", "decision": "accepted", "reason": "press fit",
      "change": "moved", "moved_mm": 5.0,
      "was": {"volume_mm3": 500.0, "center": [55.0, 35.0, 7.5]}
    }
  }],
  "review": {
    "compared_with": {"clearance": 0.5, "findings": 1, "min_volume": 0.01, "tolerance": 1e-6},
    "counts": {"new": 0, "changed": 1, "open": 0, "to_fix": 0, "accepted": 0, "fixed": 0, "not_checked": 0},
    "fixed": [], "not_checked": []
  }
}
```

With the cube moved by +11 mm instead (x = 61), the same call answers `"fixed": 1` and lists the pair under `fixed` with its old volume, place and reason. Without `review` the answer has none of these fields.

## Integration status

Built on `47d91ba1d8` of `main` (claim commit `3a20364dd6`). No conflicts were resolved. `main` was not merged in since. Not part of this change: the clearance along a movement, asked for in [check the clearance along a movement and show where parts come closest](https://github.com/tangency-labs/solidcraft/issues/39282).
