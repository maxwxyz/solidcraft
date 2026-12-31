# A joint origin picked on the rim of a hole can land beside the hole's centre

## What happens

A click on the rim of a round hole normally gives the hole's centre. Near one place on the rim it gives a point on the rim instead. The hidden end point of the hole's edge circle lies there, and it is taken as a corner of the part. Nothing marks that point on the model, so the user cannot avoid it.

The snap marker does say `Vertex` instead of `Circle center`. Whoever overlooks that gets a joint that turns about a point on the rim.

## Steps

1. Make a box of 70 × 10 × 4 mm with its corner at (−5, −45, 0) in a component of its own.
2. Drill two holes of 6 mm in it, at (0, −40, 4) and (60, −40, 4).
3. Look from the top, zoomed out until the hole is about 22 points wide on the screen.
4. Start `Joint Origin` and click the right side of the first hole's rim, at (3, −40, 4).
5. Do the same on the left side, at (−3, −40, 4).

## What I got

- Right side: a vertex at (2.454, −38.274, 4), 3 mm away from the hole's axis
- Left side: the centre at (0, −40, 4)

The same click gives the same vertex in `Joint`. Zoomed in further, the right side gives the centre too, because the hidden point is then too far from the pointer.

| Right side of the rim | Left side of the rim |
|---|---|
| ![Snap marker on the rim, beside the hole's centre](issue-hole-rim-seam-point/near-the-seam.png) | ![Snap marker on the hole's centre](issue-hole-rim-seam-point/away-from-the-seam.png) |

## What I expected

A click anywhere on the rim of a full circle gives its centre. The end point of a closed circular edge is no corner of the part and is not offered as a snap.

## Where

Seen in 0.77.0 and 0.78.0 on Linux, both built from source.
