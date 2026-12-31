# Opening a design for viewing

A design file keeps the evaluated model beside the timeline (`docs/design-container.md`): every
body of every step, each different shape once. Opening a design decodes all of them and keeps them
in memory, because an edit may need any.

`doc.open` with `for_viewing: true` decodes each shape once to check it and then keeps only its
stored bytes. On the Home page it is Open for Viewing in the menu of a recent design. Nothing opens
this way unless asked for.
A design that is already open in the window is shown and goes back to viewing, with its unsaved
changes.

## What is in memory

- The timeline, components, placements, names and sketches, as in any open design.
- For each shape its stored bytes and its counts (faces, edges, vertices, tolerance).
- The display of each shape shown, made from the stored bytes the first time it is drawn. The
  decoded geometry is let go afterwards. Placements of a part share one display, as always.

The states after the steps of the timeline share the bodies that a step left alone
(`solidcraft_doc::BodyList`), in every open design: a step's state costs a pointer for each of them,
and a copy only of the bodies it changes.

## What loads a part

Whatever reads a body's exact geometry loads that body, once, and it stays loaded: a measurement, a
section, an interference check, a projection, a joint, a feature that works on it. The bytes are
the ones a full open decodes, so faces, edges, their names and every number are the same. No
reference is ever taken from a display triangle.

A ray (`view.pick`) loads the bodies whose boxes it enters before its nearest hit; the boxes of the
others are worked out without keeping their geometry. A construction point of the whole design,
picked on a part's edge or corner, is looked for in every body and so loads them all.

`document.load_geometry` loads components (with what is placed inside them), bodies or everything
ahead of an edit. It also loads the bodies that the features of those parts read, and names them in
`dependencies`. In the window it is Load for Editing in a component's menu in the Browser.

`document.release_geometry` goes back to viewing: Back to Viewing in the menu of the top row. The
model is stored in memory as a save would write it, unsaved changes included, and taken back as an
open would take it. The design, the selection, the section, the camera and the undo steps stay. A
model that can't be stored (a body that does not come back as itself) stays loaded, and the error
says why.

`document.geometry` counts the shapes that are loaded and those that are not.

A part a change makes the timeline compute again is held as computed, like any new part. When bodies
have the names SolidCraft gave them, the first change of a design computes every feature after the
changed one again, so the parts those make are held too; later changes compute only what they reach.

## When a design opens in full

A file without a model this version can take is evaluated, and so is held in full: one saved
without its model, by another version, or signed. The reply's `warnings` says so. Saving the design
once, or going back to viewing, helps.
