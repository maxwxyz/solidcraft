# Title: Motion Study export fails when the design has its own front view

## What happens

In a design whose front was set with **Set as Front** (or **Set as Top**), exporting a motion study as an
animation is refused:

> invalid parameters for `motion.export_animation`: unknown camera field `frame` (it takes target, yaw, pitch, roll, distance, fov, up)

The same happens over the control channel, in every design: `ui.camera` always gives `frame` back (as
`null` when the design has none), and passing that reply on as the `camera` of `motion.export_animation`
is refused.

## What should happen

The animation is written from the view on screen, as in a design without its own front. A camera read with
`ui.camera` can be passed on as it is.

## Cause

`CAMERA_FIELDS` in `crates/engine/src/schema/motion_animation.rs` lists the fields a camera may have. `frame`
is not among them, though the camera writes it whenever the design has one. The Motion Study dialog passes
the camera of the window on as it is (`crates/ui-egui/src/dialogs_motion.rs`, in the export).

The fix needs more than the name in the list: `camera_keys` blends the angles between two keys, so all
keys and the base camera have to be in the same frame.

## How it was checked

Read in the code of `main` at 2e2820af152451a6d947117ed81123acc457e9c3 (0.80.0). Run as one call of
`motion.export_animation` with a camera as `ui.camera` gives it, on a branch that leaves `frame` as it is on
`main`: refused with the message above. Not clicked through in the app with a front of its own.
