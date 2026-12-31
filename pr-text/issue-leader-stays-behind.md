# The leader of a tolerance frame stays behind when its part moves

## Steps

1. Create a component that is not grounded. Put a 60 x 40 x 8 mm plate in it.
2. Add an annotation plane of that component on the front view.
3. Add a flatness frame to the plate's top face, picked at (30, 20, 8).
4. Turn the component by 90° about the X axis (`occurrence.move`, `space: world`).

## Result

The frame turns with the part. The end of its leader does not: the dot stays at (30, 20, 8), 20 mm behind the part, in empty space.

![The part from above after the turn. The dot is behind it.](../pr-pictures/issue-leader-stays-behind.png)

## Expected

The leader ends on the face it is about.

## Cause

`ModelControls::Face` saves the picked point `at` in the space of the design. `Document::resolve_model_controls` gives this point back as it was saved (`crates/doc/src/annotations.rs`). A leader to an edge is worked out from the edge as it is now, so it is right.

The same happens without a move when the face itself changes place. A frame on the top of a plate 8 mm thick, which is then made 30 mm thick (`timeline.edit`, `height: 30`), keeps its dot at z = 8, inside the part:

![The plate made thicker. The dot is not on the top face.](../pr-pictures/issue-leader-thicker-plate.png)

The STEP export of #36564 does not have this error: it ends the leader on the nearest point of the face (`point_of` in `crates/engine/src/pmi_drawing.rs`). The view could do the same.

## Tested on

The branch `claude/bold-lovelace-eus8f9`, on top of `cec6767e15`. The branch does not change this part of the view. Linux, software graphics (llvmpipe).
