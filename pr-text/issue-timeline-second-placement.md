Title: Timeline: a sketch with a curve on a second placement of a part isn't linked to the feature that makes the part

## What happens

A linked curve on the second placement of a component keeps the name of the placed body, such as `Block (Part:2)`. The timeline looks for the feature that makes a body by the body's own name, `Block`, and finds none. So it doesn't know that the sketch needs that feature.

## Steps

1. Make a component `Part` with a cylinder `Block`, radius 10 mm, height 40 mm, on the origin.
2. Copy its placement and move the copy by (100, 0, 0).
3. In the root component, sketch on XY and add a helix on the wall of the copy, picked at (110, 0, 5), with 3 turns. As a command: `sketch.helix {"face": [110, 0, 5], "body": "Block (Part:2)", "turns": 3}`.
4. Ask the timeline's dependencies whether the cylinder is a prerequisite of the sketch: `DependencyGraph::from_doc(&doc).is_prerequisite(sketch, cylinder)`.

## What is expected

True, as for a helix on the first placement.

## What happens instead

False. The range in which the sketch can be moved, and the features shown as needed by it, come from the same graph and leave the cylinder out.

## Where it shows

`collect_link_source_prereqs` in `crates/ui-egui/src/timeline_2d/deps.rs` looks `body_producers` up with the stored name. The same lines serve Edge, Face, Body, Vertex, Iso, Helix and Spun links, and Offset Curve (`FaceOffset`) has a copy of them. Tried with a helix and with a draft angle curve. Project keeps the body's own name and the placement beside it, so it is not hit in this way.

Taking the placed name back to the body's own name once, before the lookup, would serve all of them.

Seen in 0.77.0, source at 41a229ce7d (branch of pull request 44805, on `main` at 838ec51f49), which adds only its own kind of link to these lines.
