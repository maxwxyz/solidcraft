# Sketch: a dimension to the far side of an arc is refused when the arc's centre lies on or behind the reference line

**Version:** 0.78.0 (built from main `f7cc52b4b3`). On 0.77.0 only the effect on Rebuild as Timeline was seen (last section).

A half disc cannot be fully dimensioned by its width and height. The second dimension is refused, although the sketch still has one degree of freedom.

## Steps

1. New sketch on XY. Draw a line from (0, 0) to (10, 0).
2. Draw an arc with its centre at (5, 0) from the line's end to its start, so that it closes a half disc above the line.
3. Make the line collinear with the X axis and its start coincident with the Y axis. The sketch reports 2 degrees of freedom.
4. Dimension from the Y axis to the far side of the arc: 10 mm. The sketch reports 1 degree of freedom.
5. Dimension from the X axis to the far side of the arc: 5 mm.

As commands, steps 4 and 5 are:

```json
{"command": "sketch.dimension", "params": {"entities": ["y", "arc"], "far": ["arc"], "value": "10 mm"}}
{"command": "sketch.dimension", "params": {"entities": ["x", "arc"], "far": ["arc"], "value": "5 mm"}}
```

## Result

Step 5 is refused: "that dimension is already determined by k2 (Coincident), k3 (LinearDimension); add it as a driven (reference) dimension with driven: true".

The other way round, height first and width second, the width is refused in the same way.

## Expected

The dimension is accepted and the sketch is fully constrained. The arc's centre can still move up and down: with a height of 6 mm the arc through both ends of the line is a different one.

## Where the centre lies decides

Same sketch, with the line held at 10 mm between the Y axis and its end (which leaves 1 degree of freedom), and then the dimension from the X axis to the far side of the arc:

| Centre above the X axis | Height | Dimension to the far side |
|---|---|---|
| 1 mm | 6.099 mm | accepted, 0 degrees of freedom |
| 0 mm | 5 mm | refused: already determined |
| -1.125 mm | 4 mm | refused: "that would over-constrain the sketch (conflicts with k2)" |

In the last row the same value is accepted without `far`, that is for the near side, although the far side is the one that is 4 mm away.

## Likely cause (not confirmed)

The distance from the centre to the line seems to be taken without a sign. Behind the line, near and far then swap, and exactly on it the distance does not change to first order when the centre moves, so the check takes the dimension for a repeated one.

## Where it was noticed

**Rebuild as Timeline** (#44915) reports for an imported half disc that its section could not be rebuilt. It changes nothing in the design.
