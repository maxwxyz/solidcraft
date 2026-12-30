<!-- Title: Welds: a bevel groove weld with a fillet at its back says that two picks were left out, although both sides are built -->

### What happened

A tee joint gets a bevel groove weld on one side and a fillet as its own weld on the other side. Both sides are built in full. The weld still reports:

> 2 of the picks name no inside corner and were left out.

Expected: no such notice, because no pick was left out. The two picks are the faces of the groove. The fillet at the back takes its joint from them and is there.

Without the weld on the other side the notice is not shown.

### Steps to reproduce

1. Make a base plate 60 x 40 x 8 mm.
2. Make a web 12 mm thick and 32 mm high on it, 40 mm long. Its lower edge is bevelled on one side, from a root face 2 mm wide at the plate up to 11.92 mm above it (50 degrees).
3. Add a weld of the type butt with a bevel groove and a flat face, height 1 mm. Pick the bevel and the top of the plate as the groove's faces.
4. Turn on both sides, and give the other side a weld of its own: a fillet with legs of 4 mm.
5. Read the weld's notices, in the weld panel or with `weld.status`.

The status is `built`, and the picture shows the groove filled and the fillet at the back.

It is the same with symbols of ISO 2553 A and AWS A2.4.

### Design or script that shows the problem

The steps above are the whole design.

### SolidCraft version and OS

0.77.0, Linux, command line build.
