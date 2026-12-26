# Handles per tool: inventory

Status: read in the code of `main` at `bbf3c1b300` (2026-12-22). The tools of the eleven part issues and of #20225 are also checked in the web app 0.73.0, see [app-check.tsv](app-check.tsv) (in German). The others are not tried in the app. Line numbers belong to that commit. Files without a folder are in `crates/ui-egui/src/`.

A **handle** is something in the 3D view that you can drag and that changes a value of the open window. A value box without an arrow is not a handle. The same window opens for a new feature and for Edit Feature, so each row is valid for both.

| | Meaning |
|---|---|
| yes | every value that suits a handle has one |
| partly | at least one value has a handle, another one is missing |
| no | a value suits a handle, but there is none |
| not useful | only picks, a list, a file, a rule or a derived value |

## Numbers

| Tab | yes | partly | no | not useful | all |
|---|--:|--:|--:|--:|--:|
| SOLID | 8 | 16 | 29 | 65 | 118 |
| SURFACE | 4 | 3 | 12 | 14 | 33 |
| SHEET METAL | 0 | 2 | 5 | 8 | 15 |
| WELDMENTS | 2 | 1 | 5 | 0 | 8 |
| PLASTIC | 0 | 4 | 0 | 2 | 6 |
| No tab | 0 | 0 | 5 | 2 | 7 |
| **All** | **14** | **26** | **56** | **91** | **187** |

96 tools have at least one value that suits a handle. 14 of them are complete, 26 have some handles and 56 have none.

**Benefit** is how often the value is likely changed while designing. **Effort**: S uses an arrow or turn handle that exists and only needs a place and a direction, M needs a new place, a second handle or its own rule, L needs a new kind of handle or a change in the engine. Both are estimates, not measurements.

## SOLID

| Tool | Values in the window | Handle today | Status | Handle to add | Benefit | Effort | Where it is planned | Code |
|---|---|---|---|---|---|---|---|---|
| **Extrude** `solid.extrude` | Distance, Distance 2, Taper, Taper 2, start offset, To Offset, wall thickness | arrows for Distance, Distance 2 and To Offset, a dot at the base that opens the second side, a taper handle with One Side | partly | start offset, thin wall, both tapers with Two Sides, taper with Symmetric | high | M | [extrude-remaining](new-extrude-remaining.md) | `canvas.rs:1409, 1641, 1872, 2760, 4364` |
| **Revolve** `solid.revolve` | Angle, Angle 2 | turn handles for both angles, symmetric at both ends | yes | - | - | - | - | `canvas.rs:4462` |
| **Sweep** `solid.sweep` | Twist, End scale | none | no | turn handle for Twist, square grip for End scale, both at the end of the path | medium | M | [sweep-pipe-thread](new-sweep-pipe-thread.md) | `dialogs_sweep.rs:235` |
| **Loft** `solid.loft` | strength and angle at each end, connectors | handles for strength, angle and connector points | yes | - | - | - | - | `loft_handles.rs:777, 921, 963` |
| **Rib** `solid.rib` | Thickness, Depth | box for Thickness, no arrow | no | arrows for Thickness and Depth | medium | S | #36669 | `tool_definitions.rs:42` |
| **Web** `solid.web` | Thickness, Depth | box for Thickness, no arrow | no | arrows for Thickness and Depth | medium | S | #36669 | `tool_definitions.rs:42` |
| **Emboss** `solid.emboss` | Depth, Offset X, Offset Y, Angle | marker and ring for offset and angle, only with Placement handles on; box for Depth | partly | arrow for Depth | medium | S | [shell-dome-emboss](new-shell-dome-emboss.md) | `place_gizmo/emboss.rs; tool_definitions.rs:54` |
| **Hole** `solid.hole` | Diameter, Depth, counterbore and countersink sizes, drill point angle, thread depth, distances to edges | arrow for Depth; boxes for Diameter and the distances to edges; marker for the position, only with the preference Move by click or drag on | partly | arrows for Diameter, seat diameter, seat depth; turn handle for the countersink angle | high | M | [hole-sizes](new-hole-sizes.md) | `canvas.rs:1675; hole_refs.rs` |
| **Thread** `solid.thread` | Length, Offset | none | no | two arrows along the axis for Offset and Length | medium | M | [sweep-pipe-thread](new-sweep-pipe-thread.md) | `dialogs_dense.rs:2353` |
| **Box** `solid.box` | Length, Width, Height | marker for the position, only with Placement handles on | partly | one arrow for each size | high | M | #41195 | `place_gizmo/primitive.rs:237` |
| **Cylinder** `solid.cylinder` | Diameter, Height | marker for the position, only with Placement handles on | partly | one arrow for each size | high | M | #41195 | `place_gizmo/primitive.rs:237` |
| **Sphere** `solid.sphere` | Diameter | marker for the position, only with Placement handles on | partly | one arrow for each size | medium | M | #41195 | `place_gizmo/primitive.rs:237` |
| **Torus** `solid.torus` | Major radius, Minor radius | marker for the position, only with Placement handles on | partly | one arrow for each size | medium | M | #41195 | `place_gizmo/primitive.rs:237` |
| **Cone** `solid.cone` | Diameter, Top diameter, Height | marker for the position, only with Placement handles on | partly | one arrow for each size | medium | M | #41195 | `place_gizmo/primitive.rs:237` |
| **Wedge** `solid.wedge` | Length, Width, Height, four top sizes | marker for the position, only with Placement handles on | partly | one arrow for each size | medium | M | #41195 | `place_gizmo/primitive.rs:237` |
| **Coil** `solid.coil` | Diameter, Pitch, Height, Revolutions, Section size | marker for the position, only with Placement handles on; none with a sketch profile | partly | one arrow for each size | medium | M | #41195 | `place_gizmo/primitive.rs:237` |
| **Pipe** `solid.pipe` | Diameter, Wall | box for Diameter, no arrow | no | arrow for Diameter at the start of the path, second arrow for Wall | medium | S | [sweep-pipe-thread](new-sweep-pipe-thread.md) | `tool_definitions.rs:19` |
| **Dome** `solid.dome` | Height | box for Height, no arrow | no | arrow for Height | medium | S | [shell-dome-emboss](new-shell-dome-emboss.md) | `canvas.rs:278; tool_definitions.rs:9` |
| **Rectangular Pattern** `solid.pattern.rectangular` | Quantity, Pitch or Extent, both directions | arrows for Pitch or Extent in both directions; none with a spacing list or an object as the end | partly | handle for the quantity | high | M | [pattern-angle-count](new-pattern-angle-count.md) | `canvas.rs:1483, 1761` |
| **Circular Pattern** `solid.pattern.circular` | Quantity, Angle | box for Angle, no handle | no | turn handle for Angle, handle for the quantity | high | M | [pattern-angle-count](new-pattern-angle-count.md) | `dialogs.rs:2753; dialogs_dense.rs:1451` |
| **Pattern on Path** `solid.pattern.path` | Quantity, Spacing or Distance, Start | box for Spacing or Distance, no handle | no | points on the path for Spacing or Distance and for Start, handle for the quantity | medium | M | [pattern-angle-count](new-pattern-angle-count.md) | `dialogs.rs:2760; dialogs_dense.rs:2250` |
| **Bounding Solid** `solid.bounding_solid` | Margin | box for Margin, no arrow | no | one arrow for Margin | medium | S | [shell-dome-emboss](new-shell-dome-emboss.md) | `tool_definitions.rs:100` |
| **Shaft Spline** `shaft_spline.insert` | sizes from a list, Length | none | no | arrow for Length | low | M | later | `dialogs_dense.rs:1046` |
| **Joint Origin** `joint.origin` | Offsets, Angle | axes are drawn, nothing can be dragged | no | arrows for the offsets, turn handle for Angle | medium | M | #33761 (case 47) | `dialogs_assembly.rs:2330` |
| **Fillet** `solid.fillet` | Radius or chord, start, middle and end radius, Distance 1 and 2, control radii | arrow for one radius or chord, grips for a spline fillet; none for a variable or two-distance fillet | partly | one arrow for each radius of a variable fillet, two arrows for a two-distance fillet | high | M | [fillet-chamfer-values](new-fillet-chamfer-values.md) | `canvas.rs:3728; dialogs.rs:2707` |
| **Chamfer** `solid.chamfer` | Distance 1, Distance 2, Angle | arrows for both distances | partly | turn handle for Angle | high | M | [fillet-chamfer-values](new-fillet-chamfer-values.md) | `canvas.rs:656` |
| **Shell** `solid.shell` | Thickness | arrow for Thickness, only if the first pick is a flat face; it does not follow Inside, Outside or Both | partly | arrow at the rim of the opening, on the side where the wall grows; arrow also for a closed shell and a curved first pick | high | S | [shell-dome-emboss](new-shell-dome-emboss.md) | `canvas.rs:244; dialogs_dense.rs:2146` |
| **Draft** `solid.draft` | Angle | box for Angle, no handle | no | turn handle at the neutral plane | medium | M | #20225 | `dialogs.rs:2724; tool_definitions.rs:62` |
| **Parting Draft** `solid.parting_draft` | Angle | box for Angle, no handle | no | turn handle at the parting plane | low | M | #20225 | `dialogs.rs:2725; dialogs_dense.rs:2312` |
| **Scale** `solid.scale` | Scale factor, or X, Y and Z | box for one factor, nothing for X, Y, Z | no | square grips on the bounding box | medium | M | [scale-handles](new-scale-handles.md) | `tool_definitions.rs:27; dialogs.rs:2766` |
| **Combine** `solid.combine` | Offset, corner radius | none | no | arrow for Offset on a picked tool face | low | M | later | `dialogs_dense.rs:2531` |
| **Offset Face** `solid.offset_face` | Distance | arrow for Distance | yes | - | - | - | - | `canvas.rs:231` |
| **Transform Face** `solid.transform_face` | X, Y, Z Distance, Angle | triad | yes | - | - | - | - | `canvas.rs:775` |
| **Vertex Chamfer** `solid.vertex_chamfer` | Distance, Distance 2, Distance 3 | box for Distance, no arrow | no | three arrows along the three edges | low | S | [fillet-chamfer-values](new-fillet-chamfer-values.md) | `tool_definitions.rs:14` |
| **Move/Copy** `solid.move` | X, Y, Z, three angles | triad, rotation dial; Point to Point has no value | yes | - | - | - | - | `canvas.rs:775; gizmo.rs:511` |
| **Align** `solid.align` | Angle | none | no | move, turn and flip arrows | medium | M | #39481 | `dialogs_align.rs` |
| **Dogbone** `solid.dogbone` | Diameter, gap, angle limit | box for Diameter, no arrow | no | arrow for Diameter at one corner | low | S | later | `dialogs_dogbone.rs; dialogs.rs:2726` |
| **Finger Joint** `solid.finger_joint` | Quantity, Clearance, Edge offset | none | no | handle for the quantity | low | M | later | `dialogs_dense.rs:2579` |
| **Offset Plane** `construct.plane.offset` | Distance | arrow for Distance; none with a through point, there the point decides | yes | - | - | - | - | `canvas.rs:234` |
| **Plane at Angle** `construct.plane.at_angle` | Angle | turn handle with a plane as the base, or with only an axis or a sketch line; none with only an edge of a body, a face as the base or Through the axis | partly | the same handle for the remaining picks | high | S | #20225 | `canvas.rs:4729` |
| **Tangent Plane** `construct.plane.tangent` | Angle | none | no | turn handle around the axis of the round face | medium | S | #20225 | `tool_definitions.rs:64` |
| **Plane Along Path** `construct.plane.along_path` | Position | point on the path | yes | - | - | - | - | `canvas.rs:4880` |
| **Point Along Path** `construct.point.along_path` | Position | none | no | the point on the path that Plane Along Path has | medium | S | #20225 | `tool_definitions.rs:70` |
| **Joint** `joint.create` | Offsets, Angle, limits | none for the values; the preview can play the motion | no | arrows for the offsets, turn handle for Angle, later two marks for the limits | high | M | #34765 | `dialogs_assembly.rs:2214` |
| **As-Built Joint** `joint.as_built` | limits, Angle | none | no | marks for the limits | low | M | #33761 (case 47) | `dialogs_assembly.rs` |
| **Constrain** `assembly.constraint.create` | Offset, Angle | none | no | arrow for Offset, turn handle for Angle | medium | M | #33761 (case 47) | `dialogs_constrain.rs:439` |
| **Drive Joints** `joint.drive` | one value for each free motion | none in this window; the Move handles of a picked part pull the same motion | partly | arrow or turn handle on the joint | high | M | #33761 (case 46) | `dialogs_assembly.rs:2340; joint_handles.rs:719` |
| **Exploded View** `explode.create` | Scale, steps | slider in the window | no | arrow for each step | medium | L | #33768 | `dialogs_motion.rs:590` |
| **Capture Position** `component.capture_position` | X, Y, Z, Angle | none | no | triad | medium | M | #40007 | `dialogs_capture.rs` |
| **Section Analysis** `inspect.section` | Distance, two tilt angles, slice thickness | arrow, two rings, pivot, arrow for the slice | yes | - | - | - | - | `canvas.rs:1590` |
| **Socket Reach** `inspect.socket_reach` | Diameter, Length | none | no | arrows for Diameter and Length | low | S | later | `dialogs_assembly.rs:2551` |
| **Insert Gear** `gear.insert` | module, teeth, width, bore and more | none | no | arrows for width and bore | low | M | later | `dialogs_gear.rs` |
| **Insert Fastener** `parts.fastener` | Length from a list | none | no | arrow for Length that stops only at the lengths of the list | medium | M | later | `dialogs_parts.rs` |

Not useful, with the reason:

- picks only: Create Sketch, Mirror, Boundary Fill, Split Body, Split Face, Replace Face, Delete Face, Remove, Align Scan, Plane Through Axis And Point, Midplane, Perpendicular Plane, Plane Through Point, Square To Line, Plane Through Three Points, Plane Through Two Edges, Axis Through Edge, Axis Perpendicular To Face or Plane, Axis Through Cylinder/Cone/Torus, Axis Through Two Planes, Axis Through Two Points, Point at Average of Points, Point At Center Of Circle/Sphere/Torus, Point At Edge And Plane, Point Through Three Planes, Point Through Two Edges, Point At Vertex, Rigid Group, New Contact Set, Motion Trace
- none of its own, it opens Extrude, Offset Face or Fillet: Press Pull
- no geometry: Appearance, Physical Material, Change Parameters, Compute All, Delete, Configure, Display Configuration Table
- picks only; opens one of the methods below: Plane, Axis, Point
- ratio: Motion Link, Gear, Rack and Pinion
- pitch: Screw
- table: Cam
- name: New Component
- file: Insert Design
- no window: Disable Contact, Enable All Contact, Enable Contact Sets, Revert Position
- timeline: Motion Study
- results only: Measure
- no size: Interference, Component Colors, Surface Types, Bill of Materials, Review, Add Note, Add Model Datum Feature, Add Model Feature Control Frame
- file and options: Insert PCB, Insert Mesh, Insert STEP, Insert Point Cloud

## SURFACE

| Tool | Values in the window | Handle today | Status | Handle to add | Benefit | Effort | Where it is planned | Code |
|---|---|---|---|---|---|---|---|---|
| **Surface Extrude** `surface.extrude` | Distance, To Offset, Taper | arrow for Distance or To Offset | partly | turn handle for Taper | medium | M | [surface-distances](new-surface-distances.md) | `canvas.rs:254; dialogs_surface.rs:261` |
| **Surface Revolve** `surface.revolve` | Angle | box for Angle, no handle | no | the turn handles of Revolve | medium | S | [surface-distances](new-surface-distances.md) | `dialogs_surface.rs:268` |
| **Surface Loft** `surface.loft` | strength and angle at each end | the handles of Loft | yes | - | - | - | - | `loft_handles.rs:777` |
| **Surface Sweep** `surface.sweep` | Twist, End scale | none | no | the handles planned for Sweep | low | S | [sweep-pipe-thread](new-sweep-pipe-thread.md) | `dialogs_surface.rs:908` |
| **Thicken** `surface.thicken` | Thickness | box for Thickness; arrows show the side but cannot be dragged | no | make the arrow of the first face draggable | high | S | [surface-distances](new-surface-distances.md) | `dialogs_surface.rs:258; canvas.rs:5114` |
| **Offset Surface** `surface.offset` | Distance | box for Distance, no arrow | no | arrow for Distance along the normal | high | S | [surface-distances](new-surface-distances.md) | `dialogs_surface.rs:264` |
| **Offset Curve** `surface.offset_curve` | Distance | box for Distance, no arrow | no | arrow on the face, across the curve | low | S | [surface-distances](new-surface-distances.md) | `dialogs_surface.rs:269` |
| **Ruled Surface** `surface.ruled` | Distance, Angle | box for Distance, no arrow | no | arrow for Distance, turn handle for Angle | medium | M | [surface-distances](new-surface-distances.md) | `dialogs_surface.rs:264` |
| **Blend Surface** `surface.blend` | bulge at both sides | none | no | the strength arrows of Loft at both sides | low | M | later | `dialogs_surface.rs:867` |
| **T-spline Surface** `surface.tspline` | Width, Height, faces | triad on the cage while editing; none for Width and Height | partly | two arrows for Width and Height | low | M | later | `dialogs_tspline.rs; gizmo.rs:511` |
| **Extend** `surface.extend` | Distance, Angle | box for Distance, no arrow | no | arrow across the edge, in the plane that touches the face there | high | M | [surface-distances](new-surface-distances.md) | `dialogs_surface.rs:264` |
| **Surface Fillet** `surface.fillet` | Radius | none | no | arrow for Radius | medium | M | [fillet-chamfer-values](new-fillet-chamfer-values.md) | `dialogs_surface.rs:684` |
| **Surface Chamfer** `surface.chamfer` | Distance, Distance 2, Angle | none | no | the arrows of Chamfer | low | M | [fillet-chamfer-values](new-fillet-chamfer-values.md) | `dialogs_surface.rs:688` |
| **Create Form** `form.prototype.create` | sizes, number of faces | triad for the form; none for its sizes | partly | arrows for the sizes | medium | M | later | `forms_prototype.rs:1217` |
| **Edit Form** `form.edit` | position, turn, size of the picked cage parts | triad with axes, planes, rings and scale | yes | - | - | - | - | `forms_prototype.rs:1217` |
| **Convert to Freeform** `form.edit_face` | rows, columns | triad on the control points | yes | - | - | - | - | `gizmo.rs:511` |
| **Form Surface** `form.surface` | segments, Continuity | triad on the guide points | yes | - | - | - | - | `forms_prototype.rs:1217` |
| **Form Extrude** `form.extrude` | Distance, segments, layers | none in the window; later the triad on the cage | no | arrow for Distance | medium | M | later | `forms_prototype/tool_panel.rs:41` |
| **Form Pipe** `form.pipe` | Diameter at the ends and joints | none | no | arrow for Diameter at the picked node | low | M | later | `forms_prototype/tool_panel.rs` |

Not useful, with the reason:

- picks only: Boundary Surface, Patch, Trim, Untrim, Match Surface, Morph, Reverse Normal, Unstitch
- limits for the search: Midsurface
- tolerance: Stitch, Fair Surface
- file: Import Forms from a mesh program, Export Forms to a mesh program
- limits for the colours: Continuity Analysis

## SHEET METAL

| Tool | Values in the window | Handle today | Status | Handle to add | Benefit | Effort | Where it is planned | Code |
|---|---|---|---|---|---|---|---|---|
| **Flange** `sheet.flange` | Height, Angle, Bend Radius, Bend Offset, set-backs, extensions; Distance for a contour | arrow for Height on an edge flange; box for Distance on a contour flange | partly | turn handle for Angle, arrow for the contour Distance, arrows for set-back and extension at both ends | high | M | [sheet-metal-handles](new-sheet-metal-handles.md) | `dialogs_sheet.rs:3216, 624` |
| **Hem** `sheet.hem` | Length, Gap | arrow for Length | partly | arrow for Gap | medium | S | [sheet-metal-handles](new-sheet-metal-handles.md) | `dialogs_sheet.rs:3275` |
| **Fold** `sheet.fold` | Angle, Bend Radius | box for Angle, no handle | no | turn handle around the bend line | high | M | [sheet-metal-handles](new-sheet-metal-handles.md) | `dialogs_sheet.rs:1602` |
| **Jog** `sheet.jog` | Offset, Angle, Bend Radius | box for Offset, no arrow | no | arrow for Offset, turn handle for Angle | medium | M | [sheet-metal-handles](new-sheet-metal-handles.md) | `dialogs_sheet.rs:1627` |
| **Perforate** `sheet.perforate` | Diameter, Pitch, Margin | none | no | arrow for Margin | low | M | later | `dialogs_sheet.rs:1573` |
| **Press-in Hardware** `sheet.hardware` | Length for a stud | none | no | arrow for Length | low | S | later | `dialogs_sheet.rs:1656` |
| **Corner Join** `sheet.corner_join` | Overlap, Gap | none | no | arrows for Gap and Overlap | medium | M | [sheet-metal-handles](new-sheet-metal-handles.md) | `dialogs_sheet.rs:957` |

Not useful, with the reason:

- Bend Radius; heights come from the sketch: Path Flange
- picks only: Tab
- picks and rule: Convert to Sheet Metal, Recognize Sheet Metal, Create Flat Pattern
- rule or picks: Sheet Metal Rules, Refold, Unfold

## WELDMENTS

| Tool | Values in the window | Handle today | Status | Handle to add | Benefit | Effort | Where it is planned | Code |
|---|---|---|---|---|---|---|---|---|
| **Frame Member** `frame.member` | Offset A, Offset B, Angle | marker for the offsets, ring for Angle | yes | - | - | - | - | `place_gizmo.rs:480, 569` |
| **End Cap** `frame.end_cap` | Thickness, inset, Corner chamfer | none | no | arrow for Thickness | low | S | [weldment-handles](new-weldment-handles.md) | `dialogs_end_cap.rs` |
| **Endplate Connector** `frame.end_plate` | plate, bolts, weld sizes | a flat drawing in the window, nothing in the model | no | see case 31 of the shared handles | low | L | #33761 (case 31) | `dialogs_end_plate.rs` |
| **Gusset** `frame.gusset` | Leg 1, Leg 2, Thickness, clip, relief, offset | none | no | arrows for both legs, Thickness and offset | high | M | [weldment-handles](new-weldment-handles.md) | `dialogs_gusset.rs:53` |
| **Mounting Plate** `frame.plate` | Width, Height or Diameter, Thickness, X and Y offset, Angle, holes | none | no | arrows for the plate size and Thickness, marker and ring for offset and Angle | high | M | [weldment-handles](new-weldment-handles.md) | `dialogs_frame_plate.rs` |
| **Weld** `weld.create` | start, length, corners; size and height of a pass | arrows for start and length with From/To length on, a point to click at corners; none for the size | partly | arrow for the size of the weld | medium | M | [weldment-handles](new-weldment-handles.md) | `canvas.rs:3087, 3196, 3386` |
| **Rotate Member** `frame.rotate_member` | Angle | ring for Angle | yes | - | - | - | - | `place_gizmo.rs:569` |
| **Trim/Extend** `frame.trim` | Gap | none | no | arrow for Gap at the cut | medium | S | [weldment-handles](new-weldment-handles.md) | `dialogs_frame.rs` |

## PLASTIC

| Tool | Values in the window | Handle today | Status | Handle to add | Benefit | Effort | Where it is planned | Code |
|---|---|---|---|---|---|---|---|---|
| **Boss** `plastic.boss` | Height, Diameter, hole size, Draft Angle, Root Fillet, ribs | arrow for Height; marker for the position, only with Placement handles on | partly | arrows for Diameter, Hole Diameter, Hole Depth | medium | M | [plastic-handles](new-plastic-handles.md) | `dialogs_plastic.rs:94, 172` |
| **Rest** `plastic.rest` | Height, Width, Length or Diameter, Wall Thickness, Draft Angle | arrow for Height; marker for the position, only with Placement handles on | partly | arrows for Width, Length or Diameter | medium | M | [plastic-handles](new-plastic-handles.md) | `dialogs_plastic.rs:94, 242` |
| **Lip** `plastic.lip` | Height, Width, Clearance | arrow for Height | partly | arrow for Width | medium | S | [plastic-handles](new-plastic-handles.md) | `dialogs_plastic.rs:94, 207` |
| **Snap Fit** `plastic.snap_fit` | Length, Thickness, Width, Catch Depth, Catch Length, Base Height | arrow for Length; marker for the position, only with Placement handles on, then also a ring for the catch direction | partly | arrows for Width, Thickness, Catch Depth and Catch Length | medium | M | [plastic-handles](new-plastic-handles.md) | `dialogs_plastic.rs:94, 224` |

Not useful, with the reason:

- rule: Assign Plastic Rule
- table: Manage Plastic Rules

## No tab

| Tool | Values in the window | Handle today | Status | Handle to add | Benefit | Effort | Where it is planned | Code |
|---|---|---|---|---|---|---|---|---|
| **Section Stack** `mesh.section_stack` | Spacing, From, To | none | no | arrows for From, To and Spacing | low | S | later | `tool_definitions.rs:91` |
| **Tab and Slot** `solid.tab_slot` | width, quantity, clearance | none | no | arrow for the width | low | M | later | `dialogs_tab_slot.rs` |
| **Living Hinge** `solid.living_hinge` | slot length, gaps, spacing | none | no | arrows on the first slots | low | M | later | `dialogs_living_hinge.rs` |
| **Cell Grid** `solid.cell_grid` | Pitch, Angle, Depth, Margin | none | no | arrow for Margin, turn handle for Angle | low | M | later | `dialogs_cell_grid.rs` |
| **Insert Pulley** `pulley.insert` | belt width, bore | none | no | arrows for belt width and bore | low | M | later | `dialogs_pulley.rs` |

Not useful, with the reason:

- Tolerance: Convert Mesh
- percentage or triangle count: Reduce Mesh

## Sketch and drawing, only a short look

- **Sketch**: Move, Offset, Fillet, Chamfer, Rectangular Pattern and Extend use the same arrow as the 3D tools (`canvas.rs`, `sketch_transform_ui.rs:244`). Move and Copy in a sketch also have the triad. Missing are Sketch Scale (factor) and the angle of a circular pattern. Requests exist: #1639, #11935, #29544.
- **Drawing**: dimensions, views and notes are moved directly on the sheet (`dim_view.rs:2770`). #32542 asks for grips on a selected dimension. #33761 plans both parts (PR 18 and PR 20).

## How a handle appears today

- `Dialog::primary()` (`dialogs.rs:2687`) names the one main value of a window. Without it there is no value box in the model.
- `canvas::anchor()` (`canvas.rs:63`) gives the place and, for some tools, a direction. The last line of its match is `_ => (at, None)` (`canvas.rs:278`): a box, but no arrow.
- An arrow is drawn only when both are there and the value is a length. This is why Dome, Emboss, Pipe, Thicken, Offset Surface, Extend, Ruled Surface, Offset Curve, Rib, Web and Bounding Solid show a box without an arrow.
- Ready parts: `drag_arrow_to` (`canvas.rs:3590`), `rotation_handle` (`canvas.rs:5007`), `taper_handle` (`canvas.rs:4364`), the secondary value boxes (`canvas.rs:2062`), the point on a path (`canvas.rs:4880`) and the triad (`gizmo.rs`).
