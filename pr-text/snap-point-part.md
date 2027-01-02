# Snap points: keep a picked point on its part

Commit: `590d939a0cc7bb4282d3e3c75d681fcc75ab67f2`, one commit on `4efe8b2fa3957bf4761e2c17528b13120de29fd2`.

## Change

When a tool asks for a point, hovering an edge or face shows its snap points: ends, middle, centre. A picked snap point is saved together with the edge or face it belongs to, so the feature follows that part when it changes.

If points of two parts lie at exactly the same place, the point could be saved on the wrong part. Hovering the other part after the pick was enough. The dialog still showed the right part.

**Example.** `Box` is `l` × 30 × 20 mm with `l` = 40 mm. `Block` is a 10 mm cube with its corner at (20, 0, 20), exactly on the middle of the top front edge of `Box`. Start Offset Plane on the YZ plane, pick that corner of `Block` as the Through point, move the pointer over the top front edge of `Box` and press OK. Now set `l` to 80 mm. The plane should stay at x = 20 mm with `Block`. It moved to x = 40 mm, because it was saved with the middle of the edge of `Box`.

It also happened the other way round: a picked middle of an edge of `Box` was saved as the centre of a round rim of another part, once the pointer had crossed that rim.

**Cause.** The dialog remembers the snap points that were shown, to know what a picked one belongs to. It told them apart by position only. A point of another part at the same place replaced the picked one, and the lookup then found that part.

**Now.** The part is compared as well, both when a point is remembered and when it is looked up. A remembered point that is picked is no longer replaced by a later one at the same place. All callers of the lookup pass the part of the picked point.

The other position checks in `snap_wake.rs` stay as they are. Most compare the part already or only look at one part. The check that decides whether a hovered item shows anything new ignores the part on purpose, so that coincident copies do not take over from each other.

Changes a default: no

Test change: `tangent_plane_takes_a_snap_point_at_point` picked the middle of an edge of body `B` as a point without a body. The program never makes such a pick: a snap point of a body is picked with that body. The test now picks it with `B` and still checks that the row takes a point without a body.

## Validation

Run on Linux with the `ci` profile at `590d939a0cc7bb4282d3e3c75d681fcc75ab67f2`:

- New dialog test `a_pivot_keeps_its_part_where_points_of_two_parts_coincide`: passes. It covers both directions with the Pivot of Plane at Angle, and checks that the plane follows the picked part after `l` goes from 40 to 80 mm.
- `solidcraft-ui-egui` unit tests for snap points, picking, Move, Align, frames, assemblies, sections and construction: 1637 passed, 0 failed, 3 ignored.
- `cargo clippy -p solidcraft-ui-egui --all-targets -- -D warnings`: no errors.
- `cargo fmt -p solidcraft-ui-egui -- --check`: clean.

Other runs:

- The new test on `4efe8b2fa3957bf4761e2c17528b13120de29fd2` without the fix: fails in both directions. The saved reference is the centre of the other part's rim, and the middle of the edge of `Box`.
- All `solidcraft-ui-egui` unit tests at `7429c4626fc24aa911858e55666970ccda5c10d7`: 15012 passed, 1 failed, 63 ignored. The one failure is the test named under "Test change". That commit differs from the final one only in this test. The whole suite was not run again after the test was changed.

Not run: `cargo xtask ci`, tests of other crates, Windows, macOS and the web build.

## Screenshots

Both from the app, 1280 × 720, after the steps of the example, with `l` = 80 mm.

Before, built from `4efe8b2fa3`: the plane left `Block` and went to the middle of `Box`.

![Before](bilder-snap-point-part/vorher.png)

After, built from `7429c4626f`, with the same program code as the final commit: the plane stays on the corner of `Block`.

![After](bilder-snap-point-part/nachher.png)
