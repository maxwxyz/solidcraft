Sweep: keep the profile at a fixed angle to a surface along the path

### What are you trying to do

I sweep a lip, a seal groove or a trim strip along a curve that lies on a curved surface. The profile has to stay square to that surface all the way. If it turns, the groove gets a different depth on each side.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`solid.sweep`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/features.rs#L143) offers three ways to hold the profile: square to the path, parallel, or turned by one fixed direction. [`surface.sweep`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface.rs#L98) has the same.
- A fixed direction fits a flat face or a straight cylinder along its axis. Around a curved surface the normal changes, so one direction isn't enough.
- One or two guide rails can turn the profile. The rail has to be made first, for example as an offset curve, and a rail also scales the profile.
- Ruled Surface keeps an angle to a face, but only for a straight line as the profile.

### How you imagine it working

- **Orientation** gets one more choice, **Square to faces**, with a field for the faces that the path lies on.
- The profile turns with the normal of the face at each point of the path.
- Optional: an angle to the normal, 0° by default.
- If the path leaves the faces by more than 0.01 mm, the feature stops with the place and the distance. It never continues with the last direction.
- If the path crosses a sharp edge between two of the faces, the corner is treated like a corner in the path.

```json
{"command": "surface.sweep", "params": {
  "sketch": "Lip", "curves": ["l0"], "path_sketch": "Helix", "path": ["w1"],
  "orientation": {"faces": [[10, 0, 5]], "body": "Drum"}}}
```

### How to check

A cylinder ⌀20. The path is one turn of a helix on it with a pitch of 10 mm. The profile is a line of 1 mm that points straight away from the cylinder.

| | Value |
|---|---:|
| length of the path, radius 10 mm | 63.623 mm |
| length of the outer edge, radius 11 mm | 69.835 mm |
| area of the strip | 66.728 mm² |

The lengths follow from √((2πr)² + 10²), the area from the integral of that between 10 and 11 mm.

- [ ] The three values are right within 0.01.
- [ ] Every point of the outer edge is 11.000 mm away from the axis, within 0.001 mm.
- [ ] A path on a flat face gives the same solid as a fixed direction along the normal of that face.
- [ ] A path that leaves the face stops with a message that has the position and the distance.
- [ ] Twist and scale work together with the new choice, or are refused by name.
- [ ] Sweeps with one of the three existing choices don't change.

### Where the work goes

- **Kernel:** a frame along the path from the face normal instead of the minimal turn.
- **App:** the choice, the face pick, the check of the distance.

### Related

#36997 is about a sweep along a helix from an equation. #37110 and #14313 ask for body edges and faces as inputs. #34046 and #34047 are about offset curves, which are the rails of today's way around.
