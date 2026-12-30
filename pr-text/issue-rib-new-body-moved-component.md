# A Rib or Web of a sketch in a moved component is built where the sketch would be without the move

A Rib or a Web that makes a body of its own is in the wrong place when its sketch is in a component that has been moved and the feature is made with another component active. The wall is built in the frame of the sketch's component, and the new body then belongs to the component of the feature without being moved there.

## Steps

1. Create a component `Part`. In it, sketch a line on XY from (50, 10) to (50, 50).
2. Activate the top component and move `Part` up by 15 mm. The sketch is now at z = 15.
3. Make a Rib from the line: Direction Normal, Depth 10 mm, Thickness 2 mm, Operation New Body.

## Expected

The wall stands on the line as it is shown, from z = 15 to 25.

## Actual

The wall is from z = 0 to 10, 15 mm below its sketch (x 49 to 51, y 10 to 50). There is no error or warning. A Web gives the same.

It also happens with Join when no body is found to join in the active component: each wall becomes a body of its own at the wrong height. With the body to join named under the participants, the wall is in the right place.

## Where it was seen

Checked on a build of pull request #44413 at `3a97f5bc9c` with its review changes, with one line of one sketch. That path is the same as in `12f4c693c0`, the state of main the branch is built on. It has not been checked in an installed release.
