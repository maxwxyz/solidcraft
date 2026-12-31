# Holding an arrow in Extrude for a moment says "Nothing to select here"

## What happens

Press the mouse button on the arrow of `Extrude` and wait about a second before moving, for example to look at the value first. The message `Nothing to select here` appears, although the button is on the arrow and nothing is to be selected. The pull still works afterwards.

The held button is also taken as the long press that lists what lies under the pointer.

## Steps

1. Draw a rectangle of 8 × 6 mm on XY and finish the sketch.
2. Start `Extrude`. The profile is picked by itself.
3. Press the left mouse button on the tip of the blue arrow and hold it still for a good second.

The round handle for the taper angle does the same.

## What I got

![The message appears while the button is held on the arrow](issue-hold-on-arrow/hold-on-distance-arrow.png)

## What I expected

No message and no list while the button is held on an arrow or a handle of the open tool.

## Version

0.78.0, built from main at aebc7b8a6fb, Linux
