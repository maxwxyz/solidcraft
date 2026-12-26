# Interactive handles for all 3D tools: starting point

Collected on 2026-12-26 from `main` at 211dcabe10 and release 0.73.0. Please check each line against the code before relying on it.

## What exists

- Shared arrow code: `crates/ui-egui/src/canvas.rs` (`drag_arrow`, `drag_arrow_looked`, `extent_arrow`, `drag_arrow_to`, `arrow_ends`, value box beside the arrow). These dialog kinds appear most often in that file, so arrows are likely there: Extrude, Fillet, Section, Surface, Revolve, OffsetPlane, AnglePlane, PathPlane, PatternRect, Weld, Move, Hole, RotateMember, OffsetFaces, Sheet, Scale. Which of their fields have a handle has to be read in the code.
- Placement handles (move a tool to another face): `crates/ui-egui/src/place_gizmo/` for Hole, Boss, Snap Fit, Rest, Emboss, Frame Member and the base shapes. Behind Preferences, Tools, Placement handles.
- Move/Copy triad, Loft arrows (`loft_handles.rs`), joint handles in Assemble, Forms cage handles.

## What is planned or in work

- #33761 (Nathan-Dane) is the tracking issue for one shared handle and dimension system. It has a table of 85 cases and a list of 22 pull requests: #33852 and #34424 are merged, #34443, #34481, #34519, #34568, #34576, #34589, #34698, #34765, #34815, #34906 and #34985 are open. It is about *how* handles look and work. It does not list, tool by tool, *which fields* should get one.
- #41195 with draft #41203 (maxwxyz): size arrows for all base shapes.
- #33850 (MisterMakerNL): drag dimensions of finished features, drag a parameter, pull a face.
- #36669 with #36696 (maxwxyz): Rib and Web handles.
- #37763 (maxwxyz): steps for Move/Copy handle drags. #31239: step snapping on or off. #38924: larger arrows.
- #40007, #40259, #18492, #38915, #39244: single tools.
- Requests: #20512, #20222, #20225, #2402, #10647, #11985, #18489, #22918, #26900, #28548, #29544, #11935, #1639, #40922, #5921 and its parts.
- Design system: #39161, #39314, #39319.

## Files here

- `issues/<number>.md`: text and comments of the issues and pull requests above.
- `issues/open-titles.tsv`: all open issues and pull requests, 8,420 titles, for the duplicate search.
- `issues/commands-0.73.0.tsv`: all 1,247 commands with ribbon tab, panel, id, label and parameters.
