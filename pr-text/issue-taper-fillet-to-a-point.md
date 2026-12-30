Title: Fillet: a tapered fillet that closes to a point is refused

## What happens

On a plate whose top narrows to a point against a wall, a fillet with `"fit": "taper"` is refused. It should come down to 0 mm at the point.

The message is:

> SMLib fillet: operation: the blend failed (status 1001): unsupported: a blend past its faces lies on the body's boundary away from its creases

## Steps

1. Sketch the triangle (0, 0), (40, 0), (0, 20) on XY and extrude it by 15 mm.
2. On a plane at z = -15 sketch (40, 0), (0, 20), (0, 30), (40, 30) and extrude it by 45 mm, joined to the first body.
3. Fillet the top front edge at (20, 0, 15): `solid.fillet {"edges": [[20, 0, 15]], "radius": 16, "fit": "taper"}`.

## What is expected

The fillet is made, with a warning that it was fitted "on 1 of 1 edges, down to 0 mm".

## Where it shows

The engine test `tests::fillet_fit_taper_closes_to_a_point` (from #293) does exactly these steps and fails. `tests/KNOWN_FAILING_TESTS` lists it as "fillet status 1001 on the taper fit (radius 16 closing to 0), as on C++", without the number of an issue that tracks it.

Seen in 0.77.0, source at 44c47cd923 (branch of pull request 44059, on 5bd6eb14b8). The list had the same line at 5bd6eb14b8, so it is not from that branch. The test was not run on 5bd6eb14b8 itself.
