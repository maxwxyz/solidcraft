Title: `Test fails next to others: display_opacity_stays_out_of_renders_exports_and_modelling`

`cmd::browser::tests::display_opacity_stays_out_of_renders_exports_and_modelling` passes alone and fails when it shares a process with the other `render` tests of `solidcraft-engine`.

Steps, on Linux at `8e666b67a9` (#45759), with the built lib tests of `solidcraft-engine`:

1. Run them with the filter `render`: 203 passed, 1 failed, in 3 of 3 runs. The message is "an unchanged design exports the same bytes" (`crates/engine/src/cmd/browser.rs:11681`).
2. Run them with the filter `display_opacity_stays`: passed.

Likely cause, from reading the code: `capture::install_test_renderer` installs a stand-in renderer for the whole process, and several tests call it. An exported file holds a preview picture that the installed renderer draws. If another test installs the stand-in between the two exports, the bytes differ. This was not proved with a run of only the two tests.

Runs with one process per test do not show it. The exports themselves are not at fault.

Possible fix: give the stand-in to the tests that need it as an argument, as `capture::png_with` allows, or leave the preview out of this test's exports.
