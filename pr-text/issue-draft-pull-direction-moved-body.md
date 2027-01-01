# Edit Feature turns a Draft's plane and pull when its body is moved inside the component

**Version:** `main` at `47f7f0b92c771f362f7842a3f3c0957674cfe95d` (0.77.0), Linux. Reproduced with a UI test; Release 0.79.0 not tried.

## What happens

Opening a Draft with Edit Feature and pressing OK without a change gives a different part, if the drafted body has its own placement inside its component (`body_offsets` in the design file). There is no warning.

## Steps

The placement comes from an older design or from a linked design. The test sets it directly:

1. In a new component make a box of 40 x 30 x 20 mm with a corner at the origin.
2. Give the body a placement of 90° about X in its component. It now lies from y = -20 to 0 and from z = 0 to 30.
3. `solid.draft` with the face at `[0, -10, 15]`, angle 5°, pull `[0, 0, 1]`, and the fixed neutral plane through `[0, 0, 5]` across Z. The part is right.
4. Edit the Draft and press OK without a change.

| | Volume |
|---|---|
| after step 3 | 23475.07 mm³ |
| after step 4 | 24787.40 mm³ |

By hand, step 3 is 24000 - (25² - 5²) / 2 · 20 · tan 5° = 23475.07 mm³, so the part is right before the edit.

After the edit the saved pull is `[0, 0, -1]` in the body's coordinates instead of `[0, 1, 0]`, and the plane goes through `[0, 0, -5]` instead of `[0, 5, 0]`. Without the placement in step 2 the same edit changes nothing.

## Expected

OK without a change keeps the part as it is. The dialog shows the plane and the pull where they are in the design.

## Cause

The command saves the plane and the pull in the coordinates of the drafted body: component and body placement together. The Edit Feature dialog takes them back to the design with the component's frame alone (`feature_frame` in the `FeatureKind::Draft` branch of `crates/ui-egui/src/dialogs.rs`, and `refill_plane_input` for the plane). OK then maps them into the body's coordinates again, so the body's placement is applied once too often.

Parting Draft fills its plane with the same function. That case was not tried.
