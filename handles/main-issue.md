# Drag every size of a 3D tool in the model: which tool has a handle, which one still needs it

## What I want to do

When a tool window is open, I want to pull its values in the model: a depth with an arrow, an angle on an arc, a diameter from the wall. Extrude and Fillet already work like this. In most other tools I have to look away from the part, find the field and type.

This issue lists all 3D tools and says for each value which handle fits. It is the to-do list per tool. The shared handles themselves, how they look and how they react, stay in #33761.

## Today

I went through 187 commands: everything in the Solid, Surface, Sheet Metal, Weldments and Plastic tabs, and a few tools without a tab, such as the mesh tools. This is from reading the code of `main` at `bbf3c1b300`. The tools of the eleven part issues below are also checked in the web app 0.73.0, the others are not.

| | Tools |
|---|--:|
| At least one value suits a handle | **96** |
| of these complete | 14 |
| of these with some handles | 26 |
| of these with no handle | 56 |
| No handle makes sense: only picks, lists, files or derived values | 91 |

The same window opens for a new feature and for Edit Feature, so a handle works in both.

One detail explains many gaps. An arrow appears only if the tool names one main length (`Dialog::primary()`, `dialogs.rs:2687`) **and** a direction (`canvas::anchor()`, `canvas.rs:63`). If the direction is missing, the last line of that function returns only a place. Dome, Emboss, Pipe, Offset Surface, Extend and others therefore show a value box in the model, but nothing to pull. For these tools the fix is small.

Extrude in the web app 0.73.0, with an arrow for the distance:

![Extrude with an arrow for the distance and a handle for the taper](images/today-extrude-arrow.png)

Dome in the same version, with a value box and nothing to pull:

![Dome with a value box in the model and no arrow](images/today-dome-box.png)

My proposal for the kinds of handles:

![Which handle for which value](images/handle-types.png)

## Rules for all tools

They follow #33761 where it already decides something. Marked with **?** are points that need an answer, see the questions below.

| Topic | Rule |
|---|---|
| **One value, one handle** | Handle and field are the same value. Pulling changes the field, typing moves the handle. No new parameter, no new command. |
| **Length, distance, depth** | Straight arrow along the direction in which the value grows (Span in #33761). |
| **Diameter, radius** | Straight arrow from the wall outwards. The wall follows the pointer, so a diameter grows by twice the way, a radius by the way itself. |
| **Angle** | Grip on an arc around the axis (Turn). Never a straight arrow, see #10647. |
| **Position on a path** | Diamond on the curve (Station). |
| **Position on a face** | Cross in a circle that slides on the face (Surface). |
| **Scale factor** | Square grip at a corner of the box around the body (Size). |
| **Quantity** **?** | Stepped arrow, whole numbers only. #33761 says to keep a count separate from lengths but names no handle for it. |
| **Place** | On the face, edge or axis that the value moves. Not in the middle of the body. |
| **Colour** | First value in the `manipulator` colour, second value in the second colour that Extrude and Chamfer use today. Colours come from the theme. Axis colours only for real world axes. |
| **Value beside the handle** | Always shown while pulling. A click opens it for typing. Tab and Enter work as in the value box of today. |
| **Steps** | As today: lengths follow the zoom, angles go in 5° steps, Ctrl/Cmd or Alt pulls freely. #31239 and #37763 are about other steps. |
| **Limits** | A size that must be positive stops one step above zero. A signed value goes through zero to the other side. |
| **Parameters and formulas** **?** | If the field is just a parameter name, pulling changes that parameter. With a longer formula there is no handle, only the value. So a formula is never replaced by a number. This is the rule of #33850 and #41195. |
| **Value not in use** | No handle. Examples: depth with Through All, diameter of a tapped hole, pitch with a spacing list. |
| **Several handles close together** | The one being pulled wins, then the one whose field has the keyboard, then the main value. If two grips would be closer than 24 px, the less important one is hidden until you zoom in. Its field in the window still works. |
| **Esc** | During a pull: back to the value before the pull, the window stays open. Again: the window closes. Today Esc closes the whole window, checked with Extrude in the web app 0.73.0. #34481 brings the new way. |
| **Undo** | Ctrl/Cmd+Z in the open window takes back the last pull (`dialog_drag_undo.rs`). OK is one undo step. |
| **Slow models** | Arrow and number follow the pointer at once. The body follows when it is ready, at the latest when you stop or let go. |
| **Value that cannot be built** | The last good body and all handles stay. I can pull back. The message of today appears. |
| **View from the end** | A handle that points at the viewer is hidden instead of jumping. |
| **Small window** | At 960 × 600 no window, value box or other handle covers a grip. |
| **Settings** | None. Size handles are always shown, because they belong to the open window. **Placement handles** stays as it is and only controls the position marker. **?** |

## All tools

Links lead to the issue where the details are. "later" means: useful, but rarely needed, and it can wait until the shared handles are in.

<details>
<summary><b>Solid, with Construct, Assemble, Position and Inspect</b>: 53 tools</summary>

| Tool | Values | Handle today | Handle planned | Issue |
|---|---|---|---|---|
| **Extrude** | Distance, Distance 2, Taper, Taper 2, start offset, To Offset, wall thickness | arrows for Distance, Distance 2 and To Offset, a dot at the base that opens the second side, a taper handle with One Side | start offset, thin wall, both tapers with Two Sides, taper with Symmetric | [Extrude rest](new-extrude-remaining.md) |
| **Revolve** | Angle, Angle 2 | turn handles for both angles, symmetric at both ends | complete | done |
| **Sweep** | Twist, End scale | none | turn handle for Twist, square grip for End scale, both at the end of the path | [Sweep, Pipe, Thread](new-sweep-pipe-thread.md) |
| **Loft** | strength and angle at each end, connectors | handles for strength, angle and connector points | complete | done |
| **Rib** | Thickness, Depth | box for Thickness, no arrow | arrows for Thickness and Depth | #36669 |
| **Web** | Thickness, Depth | box for Thickness, no arrow | arrows for Thickness and Depth | #36669 |
| **Emboss** | Depth, Offset X, Offset Y, Angle | marker and ring for offset and angle, only with Placement handles on; box for Depth | arrow for Depth | [Shell, Dome, Emboss](new-shell-dome-emboss.md) |
| **Hole** | Diameter, Depth, counterbore and countersink sizes, drill point angle, thread depth, distances to edges | arrow for Depth; boxes for Diameter and the distances to edges; marker for the position, only with the preference Move by click or drag on | arrows for Diameter, seat diameter, seat depth; turn handle for the countersink angle | [Hole](new-hole-sizes.md) |
| **Thread** | Length, Offset | none | two arrows along the axis for Offset and Length | [Sweep, Pipe, Thread](new-sweep-pipe-thread.md) |
| **Box, Cylinder, Sphere, Torus, Cone, Wedge, Coil** | all sizes | marker for the position, only with Placement handles on | one arrow for each size | #41195 |
| **Pipe** | Diameter, Wall | box for Diameter, no arrow | arrow for Diameter at the start of the path, second arrow for Wall | [Sweep, Pipe, Thread](new-sweep-pipe-thread.md) |
| **Dome** | Height | box for Height, no arrow | arrow for Height | [Shell, Dome, Emboss](new-shell-dome-emboss.md) |
| **Rectangular Pattern** | Quantity, Pitch or Extent, both directions | arrows for Pitch or Extent in both directions; none with a spacing list or an object as the end | handle for the quantity | [Patterns](new-pattern-angle-count.md) |
| **Circular Pattern** | Quantity, Angle | box for Angle, no handle | turn handle for Angle, handle for the quantity | [Patterns](new-pattern-angle-count.md) |
| **Pattern on Path** | Quantity, Spacing or Distance, Start | box for Spacing or Distance, no handle | points on the path for Spacing or Distance and for Start, handle for the quantity | [Patterns](new-pattern-angle-count.md) |
| **Bounding Solid** | Margin | box for Margin, no arrow | one arrow for Margin | [Shell, Dome, Emboss](new-shell-dome-emboss.md) |
| **Shaft Spline** | sizes from a list, Length | none | arrow for Length | later |
| **Joint Origin** | Offsets, Angle | axes are drawn, nothing can be dragged | arrows for the offsets, turn handle for Angle | #33761 (case 47) |
| **Fillet** | Radius or chord, start, middle and end radius, Distance 1 and 2, control radii | arrow for one radius or chord, grips for a spline fillet; none for a variable or two-distance fillet | one arrow for each radius of a variable fillet, two arrows for a two-distance fillet | [Fillet, Chamfer](new-fillet-chamfer-values.md) |
| **Chamfer** | Distance 1, Distance 2, Angle | arrows for both distances | turn handle for Angle | [Fillet, Chamfer](new-fillet-chamfer-values.md) |
| **Shell** | Thickness | arrow for Thickness, only if the first pick is a flat face; it does not follow Inside, Outside or Both | arrow at the rim of the opening, on the side where the wall grows; arrow also for a closed shell and a curved first pick | [Shell, Dome, Emboss](new-shell-dome-emboss.md) |
| **Draft** | Angle | box for Angle, no handle | turn handle at the neutral plane | #20225 |
| **Parting Draft** | Angle | box for Angle, no handle | turn handle at the parting plane | #20225 |
| **Scale** | Scale factor, or X, Y and Z | box for one factor, nothing for X, Y, Z | square grips on the bounding box | [Scale](new-scale-handles.md) |
| **Combine** | Offset, corner radius | none | arrow for Offset on a picked tool face | later |
| **Offset Face** | Distance | arrow for Distance | complete | done |
| **Transform Face** | X, Y, Z Distance, Angle | triad | complete | done |
| **Vertex Chamfer** | Distance, Distance 2, Distance 3 | box for Distance, no arrow | three arrows along the three edges | [Fillet, Chamfer](new-fillet-chamfer-values.md) |
| **Move/Copy** | X, Y, Z, three angles | triad, rotation dial; Point to Point has no value | complete | done |
| **Align** | Angle | none | move, turn and flip arrows | #39481 |
| **Dogbone** | Diameter, gap, angle limit | box for Diameter, no arrow | arrow for Diameter at one corner | later |
| **Finger Joint** | Quantity, Clearance, Edge offset | none | handle for the quantity | later |
| **Offset Plane** | Distance | arrow for Distance; none with a through point, there the point decides | complete | done |
| **Plane at Angle** | Angle | turn handle with a plane as the base, or with only an axis or a sketch line; none with only an edge of a body, a face as the base or Through the axis | the same handle for the remaining picks | #20225 |
| **Tangent Plane** | Angle | none | turn handle around the axis of the round face | #20225 |
| **Plane Along Path** | Position | point on the path | complete | done |
| **Point Along Path** | Position | none | the point on the path that Plane Along Path has | #20225 |
| **Joint** | Offsets, Angle, limits | none for the values; the preview can play the motion | arrows for the offsets, turn handle for Angle, later two marks for the limits | #34765 |
| **As-Built Joint** | limits, Angle | none | marks for the limits | #33761 (case 47) |
| **Constrain** | Offset, Angle | none | arrow for Offset, turn handle for Angle | #33761 (case 47) |
| **Drive Joints** | one value for each free motion | none in this window; the Move handles of a picked part pull the same motion | arrow or turn handle on the joint | #33761 (case 46) |
| **Exploded View** | Scale, steps | slider in the window | arrow for each step | #33768 |
| **Capture Position** | X, Y, Z, Angle | none | triad | #40007 |
| **Section Analysis** | Distance, two tilt angles, slice thickness | arrow, two rings, pivot, arrow for the slice | complete | done |
| **Socket Reach** | Diameter, Length | none | arrows for Diameter and Length | later |
| **Insert Gear** | module, teeth, width, bore and more | none | arrows for width and bore | later |
| **Insert Fastener** | Length from a list | none | arrow for Length that stops only at the lengths of the list | later |

</details>

<details>
<summary><b>Surface and Forms</b>: 19 tools</summary>

| Tool | Values | Handle today | Handle planned | Issue |
|---|---|---|---|---|
| **Surface Extrude** | Distance, To Offset, Taper | arrow for Distance or To Offset | turn handle for Taper | [Surface](new-surface-distances.md) |
| **Surface Revolve** | Angle | box for Angle, no handle | the turn handles of Revolve | [Surface](new-surface-distances.md) |
| **Surface Loft** | strength and angle at each end | the handles of Loft | complete | done |
| **Surface Sweep** | Twist, End scale | none | the handles planned for Sweep | [Sweep, Pipe, Thread](new-sweep-pipe-thread.md) |
| **Thicken** | Thickness | box for Thickness; arrows show the side but cannot be dragged | make the arrow of the first face draggable | [Surface](new-surface-distances.md) |
| **Offset Surface** | Distance | box for Distance, no arrow | arrow for Distance along the normal | [Surface](new-surface-distances.md) |
| **Offset Curve** | Distance | box for Distance, no arrow | arrow on the face, across the curve | [Surface](new-surface-distances.md) |
| **Ruled Surface** | Distance, Angle | box for Distance, no arrow | arrow for Distance, turn handle for Angle | [Surface](new-surface-distances.md) |
| **Blend Surface** | bulge at both sides | none | the strength arrows of Loft at both sides | later |
| **T-spline Surface** | Width, Height, faces | triad on the cage while editing; none for Width and Height | two arrows for Width and Height | later |
| **Extend** | Distance, Angle | box for Distance, no arrow | arrow across the edge, in the plane that touches the face there | [Surface](new-surface-distances.md) |
| **Surface Fillet** | Radius | none | arrow for Radius | [Fillet, Chamfer](new-fillet-chamfer-values.md) |
| **Surface Chamfer** | Distance, Distance 2, Angle | none | the arrows of Chamfer | [Fillet, Chamfer](new-fillet-chamfer-values.md) |
| **Create Form** | sizes, number of faces | triad for the form; none for its sizes | arrows for the sizes | later |
| **Edit Form** | position, turn, size of the picked cage parts | triad with axes, planes, rings and scale | complete | done |
| **Convert to Freeform** | rows, columns | triad on the control points | complete | done |
| **Form Surface** | segments, Continuity | triad on the guide points | complete | done |
| **Form Extrude** | Distance, segments, layers | none in the window; later the triad on the cage | arrow for Distance | later |
| **Form Pipe** | Diameter at the ends and joints | none | arrow for Diameter at the picked node | later |

</details>

<details>
<summary><b>Sheet Metal</b>: 7 tools</summary>

| Tool | Values | Handle today | Handle planned | Issue |
|---|---|---|---|---|
| **Flange** | Height, Angle, Bend Radius, Bend Offset, set-backs, extensions; Distance for a contour | arrow for Height on an edge flange; box for Distance on a contour flange | turn handle for Angle, arrow for the contour Distance, arrows for set-back and extension at both ends | [Sheet metal](new-sheet-metal-handles.md) |
| **Hem** | Length, Gap | arrow for Length | arrow for Gap | [Sheet metal](new-sheet-metal-handles.md) |
| **Fold** | Angle, Bend Radius | box for Angle, no handle | turn handle around the bend line | [Sheet metal](new-sheet-metal-handles.md) |
| **Jog** | Offset, Angle, Bend Radius | box for Offset, no arrow | arrow for Offset, turn handle for Angle | [Sheet metal](new-sheet-metal-handles.md) |
| **Perforate** | Diameter, Pitch, Margin | none | arrow for Margin | later |
| **Press-in Hardware** | Length for a stud | none | arrow for Length | later |
| **Corner Join** | Overlap, Gap | none | arrows for Gap and Overlap | [Sheet metal](new-sheet-metal-handles.md) |

</details>

<details>
<summary><b>Weldments</b>: 8 tools</summary>

| Tool | Values | Handle today | Handle planned | Issue |
|---|---|---|---|---|
| **Frame Member** | Offset A, Offset B, Angle | marker for the offsets, ring for Angle | complete | done |
| **End Cap** | Thickness, inset, Corner chamfer | none | arrow for Thickness | [Weldments](new-weldment-handles.md) |
| **Endplate Connector** | plate, bolts, weld sizes | a flat drawing in the window, nothing in the model | see case 31 of the shared handles | #33761 (case 31) |
| **Gusset** | Leg 1, Leg 2, Thickness, clip, relief, offset | none | arrows for both legs, Thickness and offset | [Weldments](new-weldment-handles.md) |
| **Mounting Plate** | Width, Height or Diameter, Thickness, X and Y offset, Angle, holes | none | arrows for the plate size and Thickness, marker and ring for offset and Angle | [Weldments](new-weldment-handles.md) |
| **Weld** | start, length, corners; size and height of a pass | arrows for start and length with From/To length on, a point to click at corners; none for the size | arrow for the size of the weld | [Weldments](new-weldment-handles.md) |
| **Rotate Member** | Angle | ring for Angle | complete | done |
| **Trim/Extend** | Gap | none | arrow for Gap at the cut | [Weldments](new-weldment-handles.md) |

</details>

<details>
<summary><b>Plastic</b>: 4 tools</summary>

| Tool | Values | Handle today | Handle planned | Issue |
|---|---|---|---|---|
| **Boss** | Height, Diameter, hole size, Draft Angle, Root Fillet, ribs | arrow for Height; marker for the position, only with Placement handles on | arrows for Diameter, Hole Diameter, Hole Depth | [Plastic](new-plastic-handles.md) |
| **Rest** | Height, Width, Length or Diameter, Wall Thickness, Draft Angle | arrow for Height; marker for the position, only with Placement handles on | arrows for Width, Length or Diameter | [Plastic](new-plastic-handles.md) |
| **Lip** | Height, Width, Clearance | arrow for Height | arrow for Width | [Plastic](new-plastic-handles.md) |
| **Snap Fit** | Length, Thickness, Width, Catch Depth, Catch Length, Base Height | arrow for Length; marker for the position, only with Placement handles on, then also a ring for the catch direction | arrows for Width, Thickness, Catch Depth and Catch Length | [Plastic](new-plastic-handles.md) |

</details>

<details>
<summary><b>Tools without a tab</b>: 5 tools</summary>

| Tool | Values | Handle today | Handle planned | Issue |
|---|---|---|---|---|
| **Section Stack** | Spacing, From, To | none | arrows for From, To and Spacing | later |
| **Tab and Slot** | width, quantity, clearance | none | arrow for the width | later |
| **Living Hinge** | slot length, gaps, spacing | none | arrows on the first slots | later |
| **Cell Grid** | Pitch, Angle, Depth, Margin | none | arrow for Margin, turn handle for Angle | later |
| **Insert Pulley** | belt width, bore | none | arrows for belt width and bore | later |

</details>

<details>
<summary><b>No handle planned</b>: 91 tools</summary>

Nothing to pull here, or not in this window:

- **Only picks**: Mirror, Split Body, Split Face, Replace Face, Delete Face, Trim, Untrim, Patch, Boundary Surface, Rigid Group, Tab, and most Construct tools such as Midplane or Plane Through Three Points.
- **Opens another tool**: Press Pull opens Extrude, Offset Face or Fillet, which have their own handles. Plane, Axis and Point open one of their methods.
- **Ratio, table or time**: Motion Link, Gear, Rack and Pinion, Screw, Cam, Motion Study.
- **Results only**: Measure, Interference, Component Colors, Bill of Materials.
- **Files, rules, names**: the Insert commands, the sheet metal and plastic rules, Appearance, New Component.
- **Tolerance or quality**: Stitch, Fair Surface, Midsurface, Convert Mesh, Reduce Mesh.

</details>

## Steps

The numbers count tools whose values all have a handle. Today it is 14 of 96.

| Step | What | Complete after it | Can it start now? |
|---|---|--:|---|
| **0, running** | Base shapes #41195, Rib and Web #36669 | 23 | in review or in work |
| **1, daily tools** | [Shell, Dome, Emboss, Bounding Solid](new-shell-dome-emboss.md), [Hole sizes](new-hole-sizes.md), [Surface distances](new-surface-distances.md), and the angle of Circular Pattern from [Patterns](new-pattern-angle-count.md) | 35 | yes, with the arrow of today |
| **2, angles and edges** | Construct and Draft #20225, [Fillet and Chamfer](new-fillet-chamfer-values.md), [Sheet metal](new-sheet-metal-handles.md), quantity from [Patterns](new-pattern-angle-count.md) | 53 | angles yes, quantity after question 3 |
| **3, more shapes** | [Sweep, Pipe, Thread](new-sweep-pipe-thread.md), [Scale](new-scale-handles.md), [Weldments](new-weldment-handles.md), [Plastic](new-plastic-handles.md), [rest of Extrude](new-extrude-remaining.md) | 68 | straight arrows yes, square grips and Extrude after #34576 and #34589 |
| **4, on the shared handles** | Joint #34765, Joint Origin, As-Built Joint, Constrain, Drive Joints, Exploded View, Capture Position #40007, Align, Endplate, and the tools marked "later" | 96 | no, after #34985 |

**Files.** Most changes are in `crates/ui-egui/src/canvas.rs` (place, direction, one more arrow) and in the tool's own dialog file. The maths of a pull stays where it is, new geometry goes to `solidcore/`. Commands, parameters and the file format do not change.

**Each step is done when**

- For every value in its table: a pull of a known length gives the expected number in the field, and the finished body has the expected volume or size. Each issue names the numbers.
- The same pull works in Edit Feature.
- Field is the parameter `h`: a pull changes `h`. Field is `h / 2`: no handle, the formula is still there.
- Pull, Esc: old value, window still open. Pull, OK, one Undo: the feature is gone.
- At 1280 × 720 and 960 × 600 every grip can be reached and no two grips are closer than 24 px.
- Before and after pictures at both sizes.

## What can start now, what should wait

**Now.** All tools in this table already exist. The check for tool inputs in #34443 leaves older commands out, so an added arrow does not trip it. Straight arrows and turn handles exist on `main` as ready parts: `drag_arrow_to` (`canvas.rs:3590`) and `rotation_handle` (`canvas.rs:5007`). #36696 (Rib, Web) and #41203 (base shapes) already go this way.

**Better wait.** Extrude (#34589), Move (#34698) and joints (#34765) are being moved to the shared handles right now. Square grips, the diamond and the cross are new marks and belong to #34576 and the later steps of #33761.

**To avoid double work** every small change should only say *where* the handle is, *which way* it points and *which field* it drives. It should not draw anything of its own. When a tool moves to the shared handles, exactly this information is needed again. `docs/design/ui-architecture.md` also asks that a converted tool drops its old handler in the same change.

## Questions for the maintainers

1. **May more tools use the arrow of today**, as #36696 and #41203 do, or should all wait for #34576? My suggestion: yes for straight arrows and turn handles, because they are small and useful at once.
2. **Formulas.** Today pulling the arrow of a field with a formula writes a number over the formula. In the web app 0.73.0, `a+2` in Distance of Extrude became `18.00 mm`. #33761 and #33850 both say this should not happen. May the rule above go into the shared arrow function in one small pull request, before the tools follow?
3. **Quantity.** Is a stepped arrow at the last copy fine, or should the quantity stay a number that you click in the model?
4. **Always visible?** #41195 asks the same: should size handles depend on **Placement handles** or always show? My suggestion: always, since Extrude, Fillet and Hole do it too.
5. **Turning the direction round.** A double-click on the Extrude arrow already reverses it. #11985 asks for one click. Whatever is chosen should hold for all arrows.

## Related

#33761 shared handles. #41195, #36669, #20225, #39481 and #40007 for tools that already have an issue or a pull request. #40922 asks for a move and turn handle for loose parts of an assembly. #33850 pulls the dimensions of a finished feature without opening its window, #28277 does this for joints. #38924 is about the size of the arrows, #31239 about steps, #10647 about angle handles. #37089 is about previews that do not follow while a slider is dragged; the same preview is needed for handles.

All pictures are own drawings and only show the idea.
