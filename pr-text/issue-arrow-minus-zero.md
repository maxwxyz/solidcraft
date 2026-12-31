# An arrow pulled just past zero writes "-0.00 mm"

## What happens

Pull the arrow of `Extrude` back until the distance snaps to zero, coming from a value just below it. The field then says `-0.00 mm`. A value just above zero gives `0.00 mm`.

The value is right, only the sign is wrong. The snapped number is a negative zero, and the field prints it as it is.

## Steps

1. Draw a rectangle of 8 × 6 mm on XY and finish the sketch.
2. Start `Extrude` with a distance of 10 mm, and zoom out until the arrow snaps in steps of 1 mm.
3. Pull the arrow down by 9.7 mm, then further to 10.3 mm.

## What I got

| Pulled by | Distance field |
|---|---|
| 9.7 mm | `0.00 mm` |
| 10.3 mm | `-0.00 mm` |
| 10.6 mm | `-1.00 mm` |

## What I expected

`0.00 mm` in both cases.

## Version

0.78.0, built from main at aebc7b8a6fb, Linux
