# A sketch on an explicit plane without an origin lands at the component's origin, not the world's

## What happens

`sketch.create` takes an explicit plane `{origin?, x_dir, y_dir}` in world coordinates. Without `origin` it should be the plane through the world origin. In an active component that was moved, the sketch is placed through the component's own origin instead. The reply still says that the plane was read in world coordinates.

## Steps

1. Create a component and move its placement by -4 mm along Z. Capture the move.
2. Activate the component.
3. Call `sketch.create` with the plane `{"x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}`.
4. Do the same with `"origin": [0, 0, 0]` added.
5. Compare the saved planes with `timeline.inspect`.

## Expected

Both sketches lie in the world plane Z = 0, so both are saved with the origin [0, 0, 4] in the component.

## Actual

- Without `origin`: saved with the origin [0, 0, 0], which is Z = -4 in the world.
- With `"origin": [0, 0, 0]`: saved with the origin [0, 0, 4], as expected.

## Cause

`map_local_with_input` in `crates/engine/src/frames.rs` maps only the fields that are given. The default origin is filled in later by `custom_plane_form`, after the frame change. `sketch.redefine`, `mesh.section_stack` and `canvas.insert` go through the same lines and were not tried.

## Version

Seen in a build of `4ef038ed4f1dd7361d68673e509be0ad876d1677` with the changes of #37755, which leave these lines as they were. `main` at `bbf3c1b300` has the same lines; it was read, not built.
