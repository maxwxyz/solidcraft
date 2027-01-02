# A test of the Interference window fails now and then on a busy machine

**Test:** `dialogs_assembly::tests::interference_window_unmarks_a_saved_occurrence_pair_and_not_a_session_one` (`crates/ui-egui/src/dialogs_assembly_tests.rs`)

**What happens:** In a run of about 2100 window tests on 3 threads, with a build running beside them, it failed once:

```
crates/ui-egui/src/dialogs_assembly_tests.rs:8221:5:
the contact Unmark removes is named
```

It had failed once before in a similar run. After that it passed 35 times in a row, 30 of them under load.

**What is expected:** It passes on every run.

**What is known:** The line right before the failing one waits with `settle()` after Compute. The check works on a thread of its own (`kernel_thread("interference")` in `dialogs_assembly.rs`), so a likely cause is that `settle()` returns before the result is there when the machine is busy. This is not proven.

**Where it was seen:** On the branch of 46161, whose changes the test does not use (nothing is dragged). It was not tried on main or the last release.
