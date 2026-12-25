STEP and IGES export: include the curves of 3D sketches

### What are you trying to do

I want to hand over a wire path, the centre line of a tube, or the edge lines that a surface was built on. The receiver works in another program and needs the exact curve, not a thin tube around it.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- STEP and IGES export write solids, and open or closed surface bodies. No code was found that writes a curve without a face.
- Sketches can be exported as DXF or SVG. That is flat, so a 3D curve loses its third dimension.
- Import leaves such curves out and says so in a message ([`free_curves.rs`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/kernel-solidcore/src/step_in/free_curves.rs#L38)). #35301 asks to bring them in.

### How you imagine it working

- The export options for STEP and IGES get one checkbox, **Sketch curves**, off by default. Files stay as they are if it is off.
- On: all visible sketches of the exported components are written. In the browser, a right click on a sketch exports only that one.
- Construction curves are left out.
- Each sketch becomes one named group in the file, at the position it has in the assembly.
- Lines, arcs, circles, ellipses and B-splines are written exactly. If a curve has no exact form in the file, it is fitted within the file tolerance, and the message says which one and how far it is off.

```json
{"command": "file.export_step", "params": {
  "path": "rim.step", "sketch_curves": ["Rim line"]}}
```

Which entities to use:

| | STEP | IGES |
|---|---|---|
| group | geometric curve set in a wireframe representation | group with the sketch name |
| line | trimmed line | 110 |
| arc, circle | trimmed circle | 100 with 124 |
| spline | B-spline curve with knots | 126 |

### How to check

A 3D sketch with a line of 30 mm, an arc ⌀20 over 90° that doesn't lie in a main plane, and a control-point spline with 5 points.

- [ ] The STEP file contains 3 curves in one group with the name of the sketch. The IGES file contains one entity each of 110, 100 and 126.
- [ ] Lengths after reading back: 30.000 mm and 15.708 mm. The control points of the spline match within 0.000001 mm. This check needs #35301, or a small reader in the test.
- [ ] The same sketch in a component that is moved by (100, 0, 0): all points move by 100 mm in X.
- [ ] A design with a solid and the sketch: both are in the file, and the solid has the same volume after reading.
- [ ] Checkbox off: the file is the same as before, apart from its date.
- [ ] A sketch without visible curves gives a message, not an empty file.

### Where the work goes

- **Kernel:** curves without a face in the STEP and IGES writers. The curve entities themselves exist there, since every edge uses them.
- **App:** which sketches, the checkbox, the message.

### Related

#35301 reads the same curves. Both should agree on names and groups, and can share a test file. #39396 and PR #39846 are about splines that use a part of their range.
