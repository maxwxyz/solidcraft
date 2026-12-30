<!-- Title: Drawings: a dimension on a view of another configuration measures the wrong edge when the edge is given by its number -->

### What happened

A drawing view can show another configuration of the design than the one that is active. A dimension added there by a command, with its edge given by number, reads that number on the active configuration and not on the one the view shows. The dimension then lands on another edge without a word, or it is refused although the view shows the edge.

Expected: the number means the edge of the model that the view shows, whatever configuration is active.

### Steps to reproduce

1. Make a box 80 x 40 x 30 mm named `Box`, and cut a round hole of radius 6 mm through it from front to back, as a feature named `Hole`.
2. Configure the feature `Hole` and add two configurations: `Bored` with the hole, and `Plain` with the hole suppressed.
3. Make `Plain` the active configuration.
4. Create a drawing and place a front view at 1:1 that shows the configuration `Bored`. The view shows the hole.
5. Run `drawing.dimension.add` on this view with the length of the edge with `body` `Box` and `index` 9.
6. Run it again for the diameter of the edge with `index` 12, which is the front rim of the hole in `Bored`.
7. Repeat from step 3 with `Bored` as the active configuration and compare.

| `index` | `Bored` active | `Plain` active |
|---|---|---|
| 9, length | 30.00, edge `F1:-x\|F1:-y` | 80.00, edge `F1:-y\|F1:-z` |
| 10, length | 80.00, edge `F1:-y\|F1:-z` | 30.00, edge `F1:+x\|F1:-y` |
| 12, diameter | the hole is dimensioned | refused: "body `Box` has no edge 12" |

The view shows the same model in both columns.

### Design or script that shows the problem

The steps above are the whole design. It was seen with commands. Whether a pick in the window is affected has not been checked.

### SolidCraft version and OS

0.77.0, Linux, command line build.

### Notes

Notes, centre marks and other objects that take an edge by number may read it the same way. Only dimensions were tried. The pull request for #36558 changes this for feature control frames and datum features only.
