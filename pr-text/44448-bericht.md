# Report on the seven review hints for #44448

Commit: `d38b700ed4d33db8f3a542d2e4c233b492405b0c`, one commit directly on
`c50b35e111867f43fecc3f73460e1b6e6e9b7e40`, `main` not merged.

It is carried by the session branch `claude/upbeat-meitner-fy5b7u` as the second parent of
`693458994dac564fdcf42600a1883d7763e9b3ee`. That branch's own files do not contain the change, so take
the commit by its SHA, not the branch's files. Nothing was pushed to `claude/rib-continues-arc`.

## Hints

All seven apply and are fixed.

- 5102263076: Two contacts now count as one place only within a fixed 0.00001 mm, not within a distance that grows along the arc, so a thin wall far along the arc is no longer run through.
- 5102263046: An end that touches a support only at the middle of the wall now goes on along the arc through that support until both faces of the wall are held, and stays where it is if the arc leaves the support first.
- 5102263020: An end drawn from a free-form curve that has no exact pieces, such as a rational cubic that is no conic, is now refused with Curve instead of being run on along its last chord; Tangent and trimming are unchanged.
- 5102263063: A search arc that falls just short of a whole turn is now searched as two halves, so a very short arc of a large radius finds its support.
- 5102263008: The tooltip no longer names the first contact in any of its nine catalog entries (eight languages and British English), and both guides say that Extend ends and To support stop at the first contact and a negative offset after the length entered.
- 5102263036: `cad_geom::profile::path_end_curve` now reports a closed circle itself with the same limit of 0.001 mm, and the evaluator only chooses the refusal, as the layer rules ask.
- 5102263055: The points of the wall now come from `cad_geom::profile::wall_point_along` and the choice of levels and contacts from solidcore's `seated_run`, so the adapter only classifies points and passes contacts on.

## What ran on this commit

Tests, all passed:

- `cad-geom`: 5 selected (path ends, wall points), among them new checks for 5102263036 and 5102263055.
- `solidcore-kernel`: 2 for `seated_run`, one new.
- `solidcore-ops`: 2 for arcs, one extended for 5102263063.
- `solidcraft-doc`: 39 selected (`rib` and the new ones). The three new ones use real geometry: a sphere of radius 10 for 5102263046, a circle of radius 1000 for 5102263063 and a rational cubic for 5102263020.
- `solidcraft-engine`: the 76 unit tests for Rib, Web and the arc cases in `features_more_tests.rs`, with the volumes worked out by hand, unchanged by this commit.
- `solidcraft-ui-text`: 26.

Counter-run with the fixes taken out one by one in the code, all in one build: the `solidcore-kernel` tests failed for 5102263076 (10000.1 instead of 10000.0025) and 5102263046, the `solidcore-ops` test for 5102263063, and the three new `solidcraft-doc` tests for 5102263046, 5102263063 and 5102263020. The checks for 5102263036 and 5102263055 call functions that did not exist before, so they do not compile without the change. 5102263008 changes words only and has no test.

Clippy with `-D warnings` and all targets: `cad-geom`, `solidcore-kernel`, `solidcore-ops`, `solidcraft-kernel-solidcore`, `solidcraft-doc`. `cargo fmt --check` in both workspaces. `cargo xtask` `lists`, `maths-copies`, `raw-files`, `ui-text-ids`, `app-geometry`, `layers`, `mesh-decisions` and `ui-containers`.

## What did not run

- The full test suite, `cargo xtask ci`, the wasm build and `cargo xtask i18n`.
- The engine's integration tests and the window tests. No engine or window code changed.
- The translations were shortened by the words for the first contact (German also got its verb prefix); no native speaker has read them.

## Left open

With Curve and a gap of 0 in the plane, an end that touches a support only at the middle, and whose arc leaves it before both faces are held, is not lengthened along the arc. The older step that seats a wall along the tangent can then still run it straight on by up to the wall's thickness. This was so before, and it is not covered by a test.

No bug unrelated to this change was found.

