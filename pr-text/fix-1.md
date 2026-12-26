Title: Cylinder and Cone: a round edge selected first places the body on it

Fixes #41582

## Change

Select the rim of a boss or a hole and start Cylinder or Cone: until now the edge was put into Reference 1, but Face stayed empty, so the body stood at the origin and the edge had no effect.

Now the window opens with the flat face that the edge bounds in Face, taken at the edge's centre, and the edge in Reference 1 with Offset X and Offset Y at 0. That is exactly what you get by picking the face and then the edge in the open window, so the body also follows the edge when the part changes.

- A round edge that bounds no flat face (for example where a cone meets a cylinder) places the body at its centre, as a click on it with the Face field active does. It then has no reference edge, because there is no face to measure on.
- A straight edge selected first is unchanged: it waits in Reference 1 until a face is picked.
- A face or vertex selected together with the edge still decides the place.
- Editing an existing Cylinder or Cone is unchanged: it opens on its saved place, whatever is selected.
- The Hole window is unchanged. It also puts a round edge selected first into Reference 1, but it shows no hole until a face is picked.

The change is one function in `crates/ui-egui/src/hole_refs.rs`, called where the window takes its selection. It reads the edge's faces and circle from the exact body.

#40955 does the same for Box, Sphere, Torus and Wedge, which have a Point field instead of a Face field. The two changes do not touch the same lines.

## Validation

Not finished yet, please keep this as a draft: the interface crate with this change has not been compiled or tested so far. The two new tests are in `crates/ui-egui/src/hole_refs_ui_tests.rs`.

## Screenshots of the behavior

The rim of the boss is selected, then the command is started.

| Before (release 0.73.0) | After |
|---|---|
| `bilder/1-cylinder-before-1280x720.png` | `bilder/1-cylinder-after-1280x720.png` |
| `bilder/1-cone-before-1280x720.png` | `bilder/1-cone-after-1280x720.png` |
| `bilder/1-cylinder-before-960x600.png` | `bilder/1-cylinder-after-960x600.png` |
| `bilder/1-cone-before-960x600.png` | `bilder/1-cone-after-960x600.png` |

## Integration status

Complete in this pull request. No new text, no new setting, no change to the design format. The commands `solid.cylinder` and `solid.cone` are unchanged.

Changes a default: no

🤖 Generated with [Claude Code](https://claude.com/claude-code)
