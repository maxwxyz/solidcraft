Title: Cylinder and Cone: a round edge selected first leaves the body at the origin

### What happened

Select a round edge (the rim of a boss or of a hole), then start **Cylinder** or **Cone**. The window opens with the edge in Reference 1, but Face stays empty, Distance 1 stays blank and the new body stands at the origin. OK creates it there. Nothing says that the selected edge was not used.

The same edge clicked while the window is open works: the body goes to the edge's centre.

### Steps to reproduce

1. Make a box of 60 × 40 × 10 mm from the origin.
2. Join a cylinder to its top: base centre (40, 20, 10), ⌀16 mm, 6 mm high.
3. Click the top rim of that boss, so that it is selected.
4. Start **Cylinder** (or **Cone**).

Seen: Face is empty, Reference 1 holds the edge, Distance 1 is blank, and the preview stands at (0, 0, 0).

Expected: the preview stands on the boss, centred on the selected rim at (40, 20, 16). A face selected first already places the body, and Face plus the same rim picked in the window gives exactly this result, with Offset X and Offset Y measured from the rim.

### Design or script that shows the problem

The two steps that build the part, for `solidcraft-cli run`. The rest is in the window (steps 3 and 4), because the commands themselves take the place as parameters.

```json
[
 {"command":"solid.box","params":{"length":60,"width":40,"height":10,"corner":[0,0,0]}},
 {"command":"solid.cylinder","params":{"base":[40,20,10],"axis":[0,0,1],"radius":8,"height":6,"operation":"join"}}
]
```

### SolidCraft version and OS

0.73.0 (release build, `7d8c105d`), Linux x86_64, software rendering. The code on `main` at `d3f0f86edc` is the same in this place.

### Screenshots

`bilder/1-cylinder-before-1280x720.png`, `bilder/1-cone-before-1280x720.png`

Related: #40243 is the same kind of problem for Sphere, and #40955 changes Box, Sphere, Torus and Wedge. Cylinder and Cone are not part of either.
