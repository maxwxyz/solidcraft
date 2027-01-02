# Pictures for #46433

Built on Linux with the `ci` profile, without any change to the code, drawn on a software GPU. No tests were run.

- Before: release 0.80.0, built from the source of its tag `v0.80.0`, commit `efcae7182fcf1421e9bd59774c076fd3cf5ff350`. The finished download could not be fetched here.
- After: `c13acc65ff530c65f0d07d728fad31950bf3dbd3`, the head of the pull request.

## Steps

1. Sketch `A`, the inlet: a rectangle of 8 × 4 mm about (20, 0, 0), on the plane with X along (1, 0, 0) and Y along (0, 0, 1). Its lines are `a`, `b`, `c`, `d` from the corner (-4, -2) on.
2. Sketch `B`, the outlet: a square of 6 × 6 mm about (0, 20, 0), on the plane with X along (0, 1, 0) and Y along (0, 0, 1). Its lines are named alike from (-3, -3) on.
3. Sketch `Path` on XY: the quarter circle with a radius of 20 mm from (20, 0) to (0, 20).
4. `solid.loft` from `A` to `B` along `Path` as a new body, then Edit Feature on it.
5. For a → b the loft was edited by command to `connectors: [[{curve: a, at: 0}, {curve: b, at: 0}]]`, then opened with Edit Feature.
6. For the incomplete pair a third sketch `C`, 7 × 5 mm in the middle of the arc, was picked as a section of the a → b loft and moved between `A` and `B`. The pair still has two points for three sections.

Every picture has the camera target [13, 11.5, 0], yaw 0.9, pitch -0.5, distance 46, without perspective. It looks from below, because the turned walls are on the underside and the inside of the bend. From above, the turn cannot be seen.

## Pictures

`bilder-46433/`, all 1280 × 720:

- `before-centerline.png`: In 0.80.0 a loft along a centerline shows no connector handles, so its corners cannot be matched by hand.
- `after-automatic.png`: The same loft now shows its automatic matching, with a handle on every corner of both profiles.
- `after-a-to-b.png`: One inlet corner is matched to the next corner of the outlet, and the walls turn along the bend.
- `after-incomplete.png`: With a third section the stored pair lacks a point, so the window says what is missing and OK is off.

## Measured

| State | Area | Expected |
|---|---|---|
| 0.80.0, automatic | 822.3714 mm² | |
| After, automatic | 822.3714 mm² | 822.3714 mm² |
| After, a → b | 769.0836 mm² | 769.0836 mm² |

In 0.80.0 the window gives no message, a right-click on an outline opens no menu, and the same a → b edit by command is refused: "a loft along a centerline takes no connectors, end angle or strength: remove them, or the centerline". The loft stays as it was.

## Noticed, nothing changed

1. **Dragging does not reach the next corner.** A handle dragged from a to b stops 0.072 mm before it (stored as `a` at 0.988), because a dot keeps 0.3 % of the outline away from its neighbour. The result is 807.8032 mm², not 769.0836 mm². That limit is in 0.80.0 too. The exact a → b pair was set by command here.
2. **The button for the incomplete pair gives the wrong reason.** It reads "Remove connectors whose curve is gone", but no curve is gone: the pair lacks a point. The pull request makes the button appear in this case.
3. **The message for the incomplete pair shows an internal name:** "`connectors[0]` has 2 points: it needs one on each of the 3 sections, in order".
4. **The same button shows while a handle is held in a drag,** and goes when it is let go. 0.80.0 does this too, for a loft without a centerline.
