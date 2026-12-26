# Picked cut face after a parameter moves the section's reference

**It does not happen in release 0.73.0 or in the build of #41537, and it can't: in neither of them does a section plane follow a reference.** Whether it happens on `main` is not tested.

Tested with a box of 60 × 40 × `h` mm, `h` = 20 mm, a construction plane "Mid" at `h/2` above XY, a section on "Mid", and its cut face picked at (30, 20, 10). Then `h` was changed to 40 mm, which moves "Mid" from Z 10 to Z 20.

| | Release 0.73.0 | Build of #41537 (`4236708697`, without `main` after `218f68f468`) |
|---|---|---|
| Section plane after the change | stays at Z 10 | stays at Z 10 |
| Picking a cut face | not possible, the release has no such pick | possible |
| Picked face before the change | | Z 10, 2400 mm², 200 mm round |
| Picked face after the change | | Z 10, 2400 mm², 200 mm round, still in the plane of the section |
| Section set to "Mid" again, now at Z 20 | plane at Z 20 | plane at Z 20, and the pick is let go |

So the pick and the plane stay together, and measuring gives the size of the face that is shown.

## What this does not answer

Section planes that follow a reference (`follow` in `inspect.section`) came to `main` after both builds. I did not build `main`, as the rules for these sessions say. Reading `main` at `d0cf8a62cd` gives this, not tested:

- `Session::execute` moves the followed planes and then calls `drop_moved_cut_faces` (`crates/engine/src/lib.rs:6848`), which lets go of every pick whose plane moved. By that the suspected bug should not happen for commands.
- In the window a parameter change is worked out on a copy and taken over by `Session::accept_computed` (`crates/engine/src/lib.rs:8855`). That place moves the planes but does not call `drop_moved_cut_faces`. The window then drops picks whose point is more than 0.01 mm off the plane (`drop_gone` in `crates/ui-egui/src/cut_face.rs`), so a pick on a plain plane goes too.
- One case could slip through there: a slice that moves by exactly its own thickness. The old point then lies on the slice's other wall, and the pick would name that wall. This is the case to try first in a build of `main`.
