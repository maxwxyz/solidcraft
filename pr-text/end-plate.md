# End Plate: light a free end the preview numbers as the picked one

Commit: `93455b01731a569bb0468c22683d4e6366561af2`, one commit on `4efe8b2fa3957bf4761e2c17528b13120de29fd2`.

## Change

End Plate puts a plate on the cut end of a frame member. While the tool is open, it lights the other ends the same plate fits, and **Apply to N** adds all of them at once.

On some members the free end stayed dark and the button said **Apply to 0**, although the same plate fits there.

**Example.** A round bar, 30 mm in diameter and 300 mm long, stands upright. Start End Plate and pick its top. The foot is free and the plate fits it, but it does not light and the button says Apply to 0. Pick the foot instead, and the top lights as it should.

**Cause.** The plate goes inward by default, so the preview shortens the bar by the plate's thickness. The shortened bar numbers its faces anew. In the design the top is face 1 and the foot is face 2. In the preview the foot is face 1. The dialog compared the preview's numbers with the number of the picked face in the design, took the foot for the picked top, and left it out.

The same happened at a butt corner of two 40 × 40 × 3 mm square tubes: with the far end of one tube picked, its end at the corner stayed dark.

**Now.** An end is left out only when it is the same face in the design as the picked one. If a number matches, the dialog looks up which face of the design lies at that place. Lighting and Apply to N use the same list, so both are right. While the preview is still computing, a picked end stays out of the list, as before.

The change is in `crates/ui-egui/src/dialogs_end_plate.rs`. Nothing that is saved in a design changes.

The approach comes from a change on brett19's fork of this project, under the same licence.

Part of #44239.

Changes a default: no

## Validation

Run on Linux with the `ci` profile at `93455b01731a569bb0468c22683d4e6366561af2`:

- New dialog test `end_plate_lights_a_free_end_the_preview_numbers_as_the_picked_one`: passes. It picks the top of the bar, expects exactly the foot to light, clicks Apply to 1, and expects the foot among the picked ends and nothing left to light.
- The same test on `4efe8b2fa3957bf4761e2c17528b13120de29fd2` without the fix: fails with `the foot lights: []`.
- All `solidcraft-ui-egui` unit tests with `end_plate` in their name or module: 72 passed, 0 failed.
- `cargo clippy -p solidcraft-ui-egui --all-targets -- -D warnings`: no errors.
- `cargo fmt -p solidcraft-ui-egui -- --check`: clean.

Not run: `cargo xtask ci`, the rest of the test suite, Windows, macOS and the web build. The butt corner was seen failing on `4efe8b2fa3`, but has no test of its own and was not run again with the fix.

## Screenshots

Both from the app, 1280 × 720, seen from below. The top of the bar is picked.

Before, built from `4efe8b2fa3`: the foot is dark, Apply to 0.

![Before](bilder-end-plate/vorher.png)

After, built from `93455b0173`: the foot is lit, Apply to 1.

![After](bilder-end-plate/nachher.png)
