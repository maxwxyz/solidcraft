> **Working note, not for the PR.** The engine tests of tolerance studies pass on 34cb24d55c (that is the merge of 0210832810).
> Running now: the engine's library tests with `hostile_params_never_panic`.
> To do: clippy, and the example of a lid that clears its housing closed and touches it open.
> New since the last review: a drawing dimension fixed to another position is refused when the case is created, not only when it is evaluated. `list` counts cases it cannot judge as `unchecked_cases`.

## Validation

At 34cb24d55c:

- `solidcraft-engine --test integration`, filter `tolerance`: 69 passed, 0 failed.
- `solidcraft-engine --test integration`, filters `schema`, `drawing_view`, `component_extract`, `cmd::script`, `hostile` and `a_number_a_mode_ignores`: 883 passed, 0 failed. `hostile_params_never_panic` is a library test and not among them.
- `solidcraft-doc`, filter `tolerance_study`: 9 passed; filter `newer_file`: 14 passed. `solidcraft-feature-tolerance`: 7 passed.
- `cargo fmt --all --check`: clean.

| Case | Expected | Asserted in the engine tests |
|---|---|---|
| Housing 30 ±0.3 mm less insert 29.6 ±0.4 mm | -0.3 to 1.1 mm | equal within 1e-12 |
| The same with an insert of ±0.2 mm | -0.1 to 0.9 mm | equal within 1e-12 |
| Housing 40 mm in configuration `Long`, insert 29.5 mm | 10.5 mm | equal |
| A rib of 12 mm only its configuration has, insert 29.5 mm | -17.5 mm | equal |
| Leaf of 20 mm hinged on a plate, turned 45° | 20 + 18/√2 mm | within 1e-6 mm |
| The same turned 90° | 18 mm | within 1e-6 mm |
