# Tests: the export test for browser opacity fails when a picture test runs in the same process

`cmd::browser::tests::display_opacity_stays_out_of_renders_exports_and_modelling` (`crates/engine/src/cmd/browser.rs`) fails when `capture::tests::a_picture_thread_waits_for_a_renderer_that_is_coming` (`crates/engine/src/capture.rs`) runs at the same time in one process:

> an unchanged design exports the same bytes

**Seen at** the release commit of 0.79.0 (`eca292ab13a`), Linux: the two tests together failed 20 times in 20 runs, the export test alone never in 20 runs. Running the engine's unit tests with the filter `render` in one process also shows it every time. It doesn't show where each test has a process of its own.

**Likely cause** (from the code, not proven): the picture test installs a test renderer for the whole process 50 ms after it starts. The export test writes a design twice and compares the bytes. If the renderer is installed between the two, the second files may contain a preview picture that the first ones don't.

**Expected:** the result of a test doesn't depend on what else runs in its process.

**Possible fixes:** let the export test install the test renderer before its first export, or let the picture test wait on a state of its own, as the test after it already does with its own `coming`.

Only the tests are affected; no fault in the exports themselves was seen.
