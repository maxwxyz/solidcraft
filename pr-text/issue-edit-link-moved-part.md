Title: Edit Helix and Edit Offset Curve lose the picked face in a component that has been moved

## What happens

A helix or an offset curve in a sketch of a component that has been moved can't be edited: the dialog opens without its face, and OK asks for one. The design doesn't change.

## Steps

1. Make a component `Part` and in it a cylinder of radius 10 mm and height 40 mm, standing on the origin.
2. In `Part`, sketch a line on the plane z = 40, from (-3, 0) to (3, 0), and finish the sketch.
3. Move the component by (100, 0, 20).
4. In `Part`, make a sketch on XY. Add a helix on the wall, picked at (110, 0, 40), with 3 turns. Add an offset curve on the top face, picked at (100, 5, 60), of the line, with 2 mm.
5. Select the helix and choose Edit Helix from its menu, then the same with the offset curve and Edit Offset Curve.

## What is expected

The dialogs open with the wall and with the top face, as they do before the component is moved. OK without a change leaves the curves as they are.

## What happens instead

- Edit Helix: no face is picked. OK says "Pick a cylindrical or conical face".
- Edit Offset Curve: no face is picked. OK says "Pick the face the curve lies on".

Without step 3 both dialogs open with their face, and OK works.

## Where it shows

The link keeps its points in the frame of the sketch's component: the helix has (10, 0, 20) for the point picked at (110, 0, 40). `for_link` in `crates/ui-egui/src/dialogs_helix.rs` and in `crates/ui-egui/src/dialogs_offset_curve.rs` looks for the face at that point as if it was one of the world. The start and end points of a helix (`condition_for`) are read the same way.

In a component that is moved by less than its size the point can lie on another face, which is then picked without a word. This follows from the code and was not tried.

Draft Angle Curve had the same fault. Pull request 44805 maps the stored points with `solidcraft_engine::frames::sketch_frame` before it looks for the faces; the two dialogs can do the same.

Seen in 0.77.0, source at 41a229ce7d (branch of pull request 44805, on `main` at 838ec51f49). That branch only makes a helper of the Helix dialog visible to other modules; it changes nothing in how the two dialogs work.
