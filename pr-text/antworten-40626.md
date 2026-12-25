# Answers for the review threads of #40626

Head `7ebbda33462be76c09f569f90553967848853b8d`. Engine tests filtered to `frames::`, `hole`, `replace_face` and `cmd::face`: 1002 passed, 0 failed, 4 ignored.

- **`picked_frame`:** `picked_frame` has the search it had before, the first pick on a body at the point; only Replace Face looks its picks up by the parameter they were given for, and a unit test covers a pick in the air at the same point.
- **5057394584, `cmd/face.rs`:** Fixed in 7ebbda3346: a face given by name takes the placement the model shows under that name, and the body's own name counts only after that; the test places the part twice with the copy listed first, which was refused before.
- **5057394589, `cmd/features_more.rs`:** Fixed in 7ebbda3346: each pick records which parameter it was given for, so the target is found as `target_face` and no longer by counting; your example is in the test, and the end goes to x = 60 instead of 160.
- **5057394596, `snap_wake.rs`:** Confirmed in the running app, but these lines come unchanged from #40141, so the fix belongs there and reaches this PR from it.

The steps and a proposed fix for the last one are in `offen.md`, point 5.
