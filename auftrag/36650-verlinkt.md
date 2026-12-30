# 36614 (open) Engineering Review: track model review, inspection and machine design gaps across imported files

### What are you trying to do

I want to take a supplier assembly through a review without rebuilding its context at every step. Can I find the changed component, inspect its functional requirements, compare it with a drawing or scan, confirm critical dimensions, and pass those values to a design calculation?

### How you imagine it working

Use this issue to coordinate missing workflows across existing tools. Keep the original trackers for [model annotations](https://github.com/tangency-labs/solidcraft/issues/18275#issuecomment-7951464668), [tolerance studies](https://github.com/tangency-labs/solidcraft/issues/36583) and [STEP exchange](https://github.com/tangency-labs/solidcraft/issues/13736). Review tools, quality exchange and machine calculations can progress in parallel.

**First end-to-end example** — Open two synthetic revisions of a shaft and hub. Select the occurrence whose seat changed. Check whether a drawing still matches its diameter limits and mark that change for review. Transfer the reviewed seat sizes to a fit calculation, then reopen the study. A changed revision should identify affected evidence before a report is issued.

### Shared implementation expectations

- Keep exact model geometry, approximate mesh observations, measured data, user assumptions and calculated values identifiable. Record file revision, unit, occurrence path and source characteristic. Never treat a display triangle as an exact design feature.
- Use the existing commands, UI kit, document storage and kernel boundaries. Propose new panels or modes to the owner first. Make each action available without dialogs from a typed command. Keep resource limits, cancellation, stale state, localization, undo and partial-import diagnostics in scope.
- Each linked issue gives a first testable increment. Add nested cases in separate focused PRs. Use analytic fixtures, original examples and published exchange specifications.
- The [public planning document](https://github.com/maxwxyz/3DGmax/blob/main/PLAN.md) and [capability inventory](https://github.com/maxwxyz/3DGmax/blob/main/docs/Roadmap.md) describe use cases, including planned work. These are independent SolidCraft proposals. Existing upstream work and platform policies remain in force.

### Where to start

Choose a column of work by the question the user is trying to answer. The first items in each path can proceed in parallel. Each row owns an independent deliverable. A reference to an existing issue identifies the integration point and does not imply the feature has shipped.

| Goal | Start here | Then connect |
| --- | --- | --- |
| Review a design | #36650 viewer integration, #36651 performance | #36652 portable review, #36653 examples and help |
| Dimension from function | #36625 functional roles and datum proposals, #36626 visible zones | #36558 specification checks, #36583 functional studies |
| Recover and compare annotations | #36627 graphical evidence, #36628 revision comparison | #36629 drawing reconciliation, #36649 reconstruction verification |
| Measure, cut open, find clashes, compare and check shapes | #39276 plan for the Inspect tools | #26225 clash list, #36508 body comparison, #36612 clearance with tolerances |
| Inspect manufactured parts | #36630 scan evaluation, #36631 QIF model and results | #36643 evidence links, QIF Plans after characteristic and result validation |
| Open supplier packages | #36646 compressed STEP and XML, #36647 PRC/U3D, #36648 JT | Existing #34021 for native CAD files, #30777 for 3D PDF export |
| Check a proposed design | #36658 shaft/hub fits and #36659 shafts, bushings and bearings | #36661 gear design checks and delivery, #36662 connections, bolts, springs and belt/chain drives |

### Integration with other roadmaps

- [PMI workflow](https://github.com/tangency-labs/solidcraft/issues/18275#issuecomment-7951464668) owns authored requirements, drawings and inspection IDs. The additional review tools here consume those records independently of the original 17-issue dependency plan.
- [Tolerance Analysis](https://github.com/tangency-labs/solidcraft/issues/36583) owns 18 requests, including #36609 mixed assumptions, #36610 adjustment travel, #36611 derived chains and #36612 interference at variation limits. Start with #36586, #36587 and #36588.
- [STEP exchange index](https://github.com/tangency-labs/solidcraft/issues/13736#issuecomment-7951468031) covers #36632 persistent identities, #36633 independent validation, #36634 explicit construction history, #36635 linked assemblies, #36636 kinematics, #36637 material properties, #36639 harnesses, #36640 composite plies, #36641 additive setups, #36642 manufacturing plans, #36643 verification, #36644 alternate shape representations and #36646 compressed/XML packages.

```mermaid
flowchart LR
    roles["36625 · Functional roles"] --> zones["36626 · Zone preview"]
    roles --> ta["36583 · Tolerance studies"]
    zonecheck["36558 · Specification checks"] --> roles
    legacy["36627 · Reviewed graphics"] --> sheet["36629 · Drawing check"]
    rev["36628 · Revision comparison"] --> sheet
    sheet --> plate["36649 · Reconstruction check"]
    scan["36630 · Scan inspection"] --> evidence["36643 · Evidence links"]
    qif["36631 · QIF"] --> evidence
    viewer["36650 · Viewer"] --> archive["36652 · Review package"]
    rev --> archive
    sizing["36659 · Shaft loads"] --> pair["36661 · Gear design"]
    sizing --> mods["36662 · Connected elements"]
    ta --> fit["36658 · Interference fit"]
```

Arrows show data flow. The issues themselves describe the first independently testable increment.

<details>
<summary>Coverage audit · viewer, QA, drawings, exchange, manufacturing and release workflows</summary>

This cross-reference groups the CAD workflows retained from the [reference inventory](https://github.com/maxwxyz/3DGmax/blob/2e4c222579d773fa7a0624a60fe616fcffec58e4/docs/Roadmap.md) by workflow. It lists current integration points and proposals. Specialist gear metrology and automatic reconstruction of complete drivetrains or vehicles are outside this plan.

| Reference rows | Existing work to reuse and remaining requests |
| --- | --- |
| 8–44 · Viewing and measuring | #25335, #29586, #9927, #10192, #14555, #33461, #36392, #3837 and #33768 for targeted controls. #36650 and #36651 connect viewing, selection, clipping, exploded states, BOM, measurements and large-file work. Preserve the existing camera, navigation preferences, UI kit and theme. |
| 49–65 · PMI inventory | #36548–#36556 and #36558–#36560 cover profiles, effective fits, operators, whole features, frame relationships, general coverage, saved captures, search, validation, numbered characteristics and layout. #24180 covers weld work. Preserve the document profile and explicit overrides. |
| 66–127 · Imported evidence | #36561, #36562, #36564 and #36565 own STEP import, export, presentation and occurrence links. #36627 handles reviewed interpretation. #36628 and #36629 own changed or conflictin



---

# 25335 (open) Viewer-friendly STEP opening: parts draggable at once, and a view-only mode

### What are you trying to do

We use SolidCraft on shared shop PCs to look at STEP assemblies (whole vehicles, 500+ parts) kept on a file server. People pull modules and parts aside to see behind them (click, drag, then Ctrl+Z), the way Fusion 360 lets them.

Today an opened STEP assembly is one rigid group under a grounded component, so a drag does nothing until the user finds Placement → Unlock Contents and activates the component. Most users never find it.

### How you imagine it working

Two preferences would help, each with a settings key so they can be set on managed PCs:

1. Open imported assemblies unlocked, with the imported component active, so its modules and parts drag straight away.
2. A view-only mode for imported files: closing never asks to save, and Save and Export are off, so nobody saves a copy into the shared folder by mistake.



---

# 29586 (open) Assembly viewing for the shop floor: identify parts on hover/click, frame/pipe member info (length, material), quick display states (also for STEP)

### What are you trying to do

We use the 3D assembly on the shop floor to **build the real thing**: fire-pump skids with a few hundred parts (pumps, motors, valves, groove and threaded fittings, welded pipe spools, channel bases). Fitters stand at a laptop or tablet next to the skid and need to answer three questions fast:

1. **"What is this part?"** Point at it in 3D and see its part number, description and configuration/size (e.g. `4in 150lb Flange`, `GxG pipe`), with no hunting through the tree.
2. **"How long is this pipe or member?"** Point at a pipe spool or frame member and see its profile, material and **cut length** (e.g. `GxG · 2" Sch 40 · 316SS · 31.375 in`). Today we hide everything around it and measure by hand in a viewer.
3. **"Show me only this sub-assembly or spool."** Quickly isolate a sub-assembly, a spool or a set of parts, and save that view to come back to (a display state). The viewer we use now has none, so we hide and show parts one by one, over and over.

This applies to native SolidCraft assemblies and to **assemblies we open from STEP** (from suppliers, or from our own older CAD).

What exists in 0.59.0 and helps: Find in Browser (right-click), Select Other (long-press, includes hidden bodies), Isolate / Exit Isolation, Enable/Disable (see-through), Opacity, exploded views, Markups with pictures, the browser app on tablets. What's missing is a **quick identify card** and **frame/pipe member data** (a frame member today is a body named after its profile in mm, e.g. `Round Tube 60.325x3.9116 (2)`, with no stored cut length, material or end type), plus **display states** (#3503 / PR #21172).

### How you imagine it working

**1. Identify on hover / click (the main ask)**
- Hover shows a small card next to the cursor; a click pins it, Esc closes it. The card shows:
  - the occurrence path (`Skid > Pump train 1 > 4in Check Valve:2`);
  - part number, description, configuration row, material, finish and free properties (e.g. Vendor);
  - BOM item number and quantity in the assembly.
- The click also selects it in the Browser and scrolls the tree to it (an option: "sync Browser with 3D picks").
- It works the same on STEP imports, using the STEP product name and the colour, plus anything later set with `component.metadata.set`.
- A command (`inspect.identify {at|occurrence}`) returning the same card as JSON, so agents and plugins can use it.

**2. Member data for frames and pipe**
- Every frame or pipe member keeps: profile and size, material, **cut length** (and length over end cuts), end cut type and angles, and the end-connection type (e.g. grooved, welded or threaded, set by the user).
- The identify card shows them, in the design's units and length format (`31 3/8"`). The same data feeds a cut list (#4003).
- For bodies imported from STEP: an option to recognise straight tube/pipe bodies and report their OD, wall and length.

**3. Display states that are quick to make during assembly**
- "New display state from what's shown" in one click, plus an update button; a list to switch between them. Builds on #3503 / PR #21172.
- Also **for STEP imports**, saved in the design (or a sidecar file beside the STEP, as markups do), so a supplier's STEP can carry our states without changing the file.
- Isolate a sub-assembly, a spool or a selection in one click; "Show what touches this" (neighbours) to see what it connects to.

**4. Other things that help when assembling from the model**
- **3D balloons:** show BOM item numbers on the parts in 3D, toggled on and off, matching the drawing's parts list.
- **Search** by part number or item number: highlight and count every instance.
- **Colour by property** (material, vendor, BOM type, spool), and a toggle to hide all hardware (fasteners, BOM type `purchased` or a category).
- **Measure with assembly snaps:** pipe centreline to centreline, centreline height from the skid bottom, member length in one pick.
- **Build steps:** an ordered list of display states or exploded steps ("step 3: set pump, bolt to base") with Next/Back, for simple work instructions.
- **A read-only viewer mode** for the shop: no editing commands, big touch targets, opens `.sc` and STEP, works offline (related: #24393, and the tablet work).
- **Markups from the floor:** a fitter pins a note and photo to a part ("flange rotated 45°?") and the engineer answers. Markups exist; a viewer-mode shortcut would make them usable there.

SolidCraft 0.59.0, Windows 11 (Linux planned); we'd be glad to test any of this on real skid assemblies.

## Kommentar von maxwxyz

A small example for the member card in item 2. I ran the unmodified SolidCraft v0.70.0 release CLI on macOS. I used an XY path (0,0) → (300,0) → (300,200) and centered 40 × 30 × 3 mm rectangular tubes. The sketch stays the same in every row.

| Corner | Horizontal extent | Vertical extent |
|---|---:|---:|
| First runs through, no gap | 320 mm | 180 mm |
| First runs through, 2 mm gap | 320 mm | 178 mm |
| Second runs through, 2 mm gap | 278 mm | 220 mm |
| Mitre, 2 mm gap | 318.586 mm | 218.586 mm |

These are `inspect.measure` body extents **along the stock axes** for this axis-aligned example. `frame.multi_trim` with `members: ["l2","l1"]` reproduced the third row. A generic world bounding box would give the wrong answer after rotating the assembly.

I'd show the profile and finished long-point length on hover. Pinning the card should reveal the ends, which member passes through, and where the value comes from. Link to the same piece as the saw list in #29992. Show the path dimension separately. A supplier STEP with unknown cuts should say which measurements are inferred.

A useful check is to pin the first member, reverse the corner priority and rotate the assembly. The length should change only on the first edit. [NX Structure Designer](https://blogs.sw.siemens.com/designcenter/designcenter-nx-structure-designer/) connects member trimming to consolidated parts and drawings.

🤖 Generated with ChatGPT Codex

## Kommentar von FLG-Git-Code

@maxwxyz, thank you, that table shows it well, and yes to all of it: the profile and the finished long-point length on hover, measured along the stock's own axis, and the ends, the member that passes through and where the value comes from once the card is pinned.

What matters most in our shop is that the length is the same number as in the saw list, because people cut from the list and check on the model. For supplier STEP files, "inferred" beside a measured length would be just right.

_Written with help from Claude Code (Claude Opus 5.6)._

---

# 35085 (open) Multi window - Independent visibility states for multiple views of the same document

### What are you trying to do

When opening the same document in multiple windows (using Open View in New Window), it would be very useful to be able to have *different visibility states* in each window.

Currently, visibility changes are shared across all views of the same document. This makes it impossible to use multiple windows to inspect different aspects of a model simultaneously.

### How you imagine it working

Each view/window should maintain its own visibility state, independently of other views displaying the same document.

For example:

- Window 1 displays the complete assembly
- Window 2 displays only a specific component and its associated sketches

Hiding or showing a body, component, sketch, or other object in one window should not affect its visibility in the other windows.

Visibility could be treated as a view-specific property rather than a document-wide property, while keeping the underlying model and feature history shared between windows.

Camera orientation and visibility would then be independently configurable for each view.



---

# 9927 (closed) Add quick geometric inspection / measurement readout (like Autodesk Fusion 360)

## Actual behavior
Currently, checking quick properties like edge radius, length, or distance lacks an integrated, instant readout.

## Reproduction
Not provided

## Expected behavior
When selecting an entity (such as an edge), instantly display key properties (e.g., 1 Edge | Radius: 47.50 mm or length/angle) in the status bar or a HUD overlay, similar to the workflow in Autodesk Fusion 360.

## Operation context
No command error was recorded.

The screenshot shows the current view.

## Settings and selection

Selected items (including occurrence paths):
    [
        Edge {
            body: "Body44",
            index: 32,
            point: Vec3 {
                x: 45.767754495262345,
                y: -12.710729658890333,
                z: 7.0,
            },
        },
    ]

Latest modeling operation:
Feature 6: "Fillet12"
    {
      "type": "fillet",
      "edges": [
        [
          39.1824,
          5.0,
          1.0
        ],
        [
          39.1824,
          -5.0,
          1.0
        ],
        [
          -39.1824,
          5.0,
          1.0
        ],
        [
          -39.1824,
          -5.0,
          1.0
        ],
        [
          35.7999,
          16.6934,
          1.0
        ],
        [
          35.7999,
          -16.6934,
          1.0
        ],
        [
          -35.7999,
          16.6934,
          1.0
        ],
        [
          -35.7999,
          -16.6934,
          1.0
        ]
      ],
      "radius": "d83"
    }

Failing features: none

Messages (last 2 of 2):
    7 min ago info: "Open done"
    7 min ago info: "recovered 38cl: save it to keep it"

## Environment
    "SolidCraft 0.28.0 (ee6b856, built 2026-10-31)\nOS: windows x86_64\nRenderer: GPU, NVIDIA GeForce RTX 3080 (Dx12, DiscreteGpu)\nWindow: custom title bar\nDesign: 38cl (6 features, 1 body)"

Revision: 20
Camera:     Camera {
        target: Vec3 {
            x: 27.354535787624968,
            y: -0.09415828204019971,
            z: 0.8509896341057277,
        },
        yaw: -0.848,
        pitch: 0.6027953267948967,
        roll: 0.0,
        distance: 108.08828151118767,
        fov: 0.0,
        up: Z,
    }


## Visual context
Attach the reviewed screenshot or a short example showing the problem.

Window: 1720×1385 logical points; 1.00 physical pixels/point


## Kommentar von dudedagger42

**Triage by dudedagger42:** Measure (Inspect tab, shortcut I) already reports distances between picked items, so the request here is for those values to appear on selection without opening the command first.

<!-- solidcraft-triage-kit v2.23 https://github.com/dudedagger42/SolidCraft-Triage-Kit -->

---

# 10192 (open) Add active edges and rotation arrows to the ViewCube

### What are you trying to do

Hey team!

Another quick UX suggestion for 3D navigation, specifically around the **ViewCube**.

Currently, the ViewCube only highlights and allows clicking on the main faces and the corners. It works nicely, but coming from Fusion 360 and other CAD tools, there are two navigation habits that are really missing:

1. **Clickable Edges:**
Right now, you can click a Face (orthogonal view) or a Corner (isometric view), but the **Edges between faces** aren't selectable. It would be great to make these edges interactive/hoverable so clicking one smoothly aligns the camera to that 45° isometric angle between two adjacent faces (e.g. Front-Top, Right-Bottom).

2. **Roll & Rotate Arrows around the cube:**
It would be super handy to have contextual rotation controls around the cube:
* Curved arrows in the top corners to **roll the view 90° clockwise/counter-clockwise** around the current look-at axis.
* Directional arrows next to the cube faces to quickly flip the view 90° in that direction (Up, Down, Left, Right).

These two additions would make reorienting parts and checking specific angles through the ViewCube much faster without having to manually orbit.

Thanks!

### How you imagine it working

_No response_

## Kommentar von dudedagger42

**Triage by dudedagger42:** In 0.28.0 the cube already draws the rotation controls you describe: four arrows around it (Orbit left/right/up/down 90°) and two curved arrows at the top corners (Rotate view clockwise/counterclockwise 90°). They appear while the pointer is over the cube.

The edge clicks are the part that is not there: an edge belongs to the face it sits on, so clicking one gives that face's straight view, and the 45° angles come from the eight corner squares. #6064, still open, asks for the same clickable edges.

<!-- solidcraft-triage-kit v2.23 https://github.com/dudedagger42/SolidCraft-Triage-Kit -->

## Kommentar von ewansavinkoff

My bad, completely missed that the rotation arrows appear on hover in 0.28.0 — thank you for pointing that out! 

Regarding the edges: exactly, in Fusion (and other CADs), the edges between faces act as dedicated hitboxes to orient the camera at a 45° angle between two adjacent faces, rather than belonging to a single face. I'm attaching a quick visual comparison between the ViewCube in Fusion 360 and SolidCraft to illustrate the difference.

Glad to know this is already tracked under #6064. Thanks again for the quick triage!

<img width="3072" height="4080" alt="Image" src="https://github.com/user-attachments/assets/2030b0d6-7403-43d1-81bb-d461c759eaa3" />

<img width="3072" height="4080" alt="Image" src="https://github.com/user-attachments/assets/175d3efb-2a41-4cc8-b810-82ab1a993e8e" />

## Kommentar von theironchef

Retested on main of Dec 29 (4600a93f718, 0.77.0, Linux), in the window, with clicks sent by a script.

The built-in cube is gone since 0.43, but a view navigator of your own does what is asked here: View Navigator can use any body, and each of its faces is a view to click.

A 30 mm cube with its twelve edges chamfered by 5 mm was set as the Custom navigator (Preferences › Navigation › View navigator › Custom):

- A click on the chamfer between the front and the top turned the view to exactly 45° between the two (yaw -90°, pitch 45°).
- A click on the upright chamfer between the front and the right turned it to 45° between those (yaw -45°, pitch 0°).
- The arrows for quarter turns up, down, left and right, the two for rolling the view, Home and Turn Around stand round it while the pointer is there.

On a plain cube without chamfers only the faces can be clicked, not the edges between them. The navigator is kept for all designs, so it has to be made once.

---
_Generated by [Claude Code](https://claude.ai/code)_

---

# 14555 (open) Feature request: Multiple saved section views and multi-plane sectioning

### What are you trying to do

**Current behaviour**
Only one section analysis can be saved and viewed at a time.

**Problem**
In complex assemblies, a single section is often not enough to understand the design. Users must repeatedly redefine a section to check different areas, which is slow and makes it hard to compare cuts.

**Benefit**
Faster inspection of internal features, clearances and part interfaces in complex assemblies, with less repeated setup.

### How you imagine it working

**Requested features**

1) Multiple saved sections. Let users create, name, store and switch between several section views per part or assembly. Useful additions:

- A list or tree of saved sections, each with its plane, offset and orientation

- Show/hide or toggle between sections quickly

- Sections saved with the model so they persist between sessions and are shared with collaborators

2) Multi-plane sectioning. Allow two or more section planes at once (for example XZ and YZ together) to create a quarter or corner cut. This makes it possible to see inside complex structures where a single cut hides the area of interest.
- Option to flip which side of each plane is removed
- Support for arbitrary planes, not only the principal XY / XZ / YZ planes



## Kommentar von smathles

+1. This is pretty critical for my workflow in Inventor, would love this to be added.

Would additionally prefer that the state is not entirely removed when triggering section view with a keybind (on Inventor, this prompts a window as below, where I can choose to edit the last section view, or just do an entirely new one as below):

<img width="564" height="218" alt="Image" src="https://github.com/user-attachments/assets/039b0847-db83-4fc9-80d0-2208c3a8356e" />

Personally, I'm not a fan of the big "section" view notice in the window, as it seems obvious that a section view is taking place. This could be shown in a more subtle way IMO.

<img width="761" height="798" alt="Image" src="https://github.com/user-attachments/assets/f1a6580e-e905-4dbe-93dd-919efa6022e4" />

## Kommentar von brunetton

If I understand well, #24607 adds a way to save sections; but not a way to define multiple sections at the same time isn't it ?

## Kommentar von brunetton

I miraculously managed to actually have a double section (HURRAY ! I can continue my work without defining a big box and make a big cut with every bodies)

<img width="798" height="342" alt="image" src="https://github.com/user-attachments/assets/73759dcb-89dd-4bcc-9333-0e4e4f6ce450" />

But I've absolutely **no idea** of how I managed to do it. I think this is a kind of bug in the state machine mechanism playing with save / delete / rename (without honestly understanding what I was doing as I really don't understand UX here :s)

## Kommentar von maxwxyz

For the question about getting two cuts at once, the current editor has a route that doesn't require renaming or deleting anything. Start Section Analysis, select the first plane and press **Apply**. The first cut stays and the plane picker clears. Pick the second plane and press **Save**. The two eyes under **Analysis** let you toggle them independently. That sequence is covered by the [v0.70.0 UI test](https://github.com/tangency-labs/solidcraft/blob/v0.70.0/crates/ui-egui/src/section_browser_tests.rs#L447-L471).

I verified the underlying operations with SolidCraft [v0.70.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.70.0) release CLI on macOS 27.3 arm64. On a block spanning X = 0–60 and Z = 0–30, run `inspect.section` with `{"plane":"XY","at":10}`, then `{"plane":"YZ","at":20,"add":true}`. Both IDs are active. `inspect.section.save` with `{"name":"Review"}` keeps the pair together, and `inspect.section.show` recalls it.

A short hint beside Apply that the next pick starts another plane would help discovery (#33461). There is also a useful distinction for future corner cuts. The current planes keep the material common to both sides. Keeping three quarters by removing just one corner needs a union of kept sides (#36554).

🤖 Generated with ChatGPT Codex

---

# 33461 (open) Section analysis - quick'n simple multi-plane sectioning by using shift-click to add a new plane

### What are you trying to do

There are some issues about the need to have multi-plane sectioning in section analysis (#14555 typically); and some beginning of implementations that have been left (https://github.com/tangency-labs/solidcraft/pull/2438, https://github.com/tangency-labs/solidcraft/pull/8733 that was a very good starting point IMHO).

I personally do **not** understand how to activate multiple sections views at the same time from the current Section Analysis Editor tool:

   <img width="245" height="471" alt="image" src="https://github.com/user-attachments/assets/251956b8-533b-4e98-92bf-ef049448b923" />

Sometimes I manage to have one playing with save/rename/delete, but it's quite random and I didn't get the logic behind:

<img width="516" height="216" alt="image" src="https://github.com/user-attachments/assets/7e5c09c1-0a4c-4f45-9593-4b535a8723a4" />

I'd like to have a quick way to define multiple sections planes.

### How you imagine it working

While defining plane with Section Analysis Tool, **shift click add a new plane**

<img width="793" height="538" alt="image" src="https://github.com/user-attachments/assets/005e8fcc-dedf-4a39-99dc-807d122b3c1e" />

Each new section should add a "floating widget" on the top of the view to edit it, close it. In combination with #30412 it would be super easy, intuitive and efficient IMHO.

<img width="919" height="634" alt="image" src="https://github.com/user-attachments/assets/6042b723-ec59-42fa-91f4-16d5ff1239e5" />

This would be a simple and efficient way to define multi-planes sections without dealing with saved sections when we do not need them.



---

# 36392 (open) Section Analysis: choose which bodies each plane cuts and keep that choice in saved sections

### What are you trying to do

I want to look inside a housing while the shaft and fasteners stay visible and whole. Hiding those bodies loses the context. A modelling cut changes the design.

In SolidCraft 0.69.1, make two 20 mm cubes A and B at corners (0, 0, 0) and (30, 0, 0). In Section Analysis, cut parallel to XY at Z = 10 mm. Both cubes get a hatched face. Saving and reopening the section preserves the plane, but there is no way to cut just A.

### How you imagine it working

- Keep cutting all bodies by default, including in older designs.
- Let each plane cut only the chosen bodies or leave the chosen bodies whole. For example, choosing only A and excluding B should give the same view in this example.
- Keep the choice when editing, hiding, showing, undoing or saving the section. Picking, edges and hatching should agree with the visible cut.
- In an assembly, let users distinguish individual occurrences. A useful extension would be to choose whether selecting a parent includes its children.

This concerns the existing 3D Section Analysis tool and its command. Named sections and multiple planes already have #14555, #20652 and #24607. Drawing sections are separate (#13046).

🤖 Generated with ChatGPT Codex



---

# 3837 (open) [M9] Exploded views: steps, easing and trail lines

## What

An exploded view today is one flat set of moves and a scale slider. M9 turns it into a sequence:

- an exploded view holds **steps**; each step moves some occurrences,
- the view has an **easing** that blends one step into the next,
- the view can draw **trail lines**: a dashed line from every moved occurrence back to the place it is assembled in,
- the dialog gets a step list, a scrubber over the whole sequence and play/pause/loop,
- a **translation gizmo** in the viewport pulls the picked occurrence along X, Y or Z while the dialog is open.

The design is not changed: an exploded view is shown only, exactly as today (`Session::pending_moves`).

## Why

An assembly that comes apart in one jump is hard to read: the parts end up in the right places, but the eye cannot follow how they got there, and nothing says where a part came from. Steps let a user see the explosion one move at a time, and the trail lines say where each part was assembled.

## How

Everything is a command, in the `explode.*` family:

| command | what it does |
|---|---|
| `explode.create` | makes a view: `name?`, `scale?`, `moves?`, `trail_lines?` (default true), `easing?` (default `ease_in_out`) |
| `explode.edit` | changes a view: `name?`, `trail_lines?`, `easing?` |
| `explode.step_add` | adds a step: `name?`, `moves?`, `duration_ms?` |
| `explode.step_edit` | changes a step: `step` (index or id), `name?`, `moves?`, `duration_ms?` |
| `explode.step_delete` | removes a step |
| `explode.step_reorder` | moves a step: `from`, `to` |
| `explode.show` | shows the view: `step?`, `progress?`, `time?` (ms into the whole sequence) |
| `explode.list`, `explode.delete` | as before |

The pose at step `k` and progress `p` is `Σ_{j<k} move_j(o) + ease(p)·move_k(o)`; every move of an occurrence adds up, within a step as well as across the steps. A view with no steps shows the assembled placement.

The trail lines are worked out every time the scene is built, from the design and the moves shown — nothing about them is saved. They join each moved occurrence's assembled place to its exploded place, and they are depth-tested, so the model hides one that lies behind a body.

## Done when

- `cargo test -p solidcraft-doc --lib`, `-p solidcraft-engine --lib`, `-p solidcraft-render --lib` and `-p solidcraft-ui-egui --lib` pass
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo xtask layers` are clean
- showing a view never changes the design, and a capture or a sketch on an exploded part refuses rather than writing the exploded pose into the design


## Kommentar von maxwxyz

**A small test for moving just one occurrence from the dialog**

In SolidCraft CLI 0.77.0 on Linux x86_64 I made a Base and Pin assembly. I supplied one move to `explode.create` for Pin, 15 mm along +Z. Showing the view and reading back the moves gave exactly one translation, (0, 0, 15) mm, for Pin.

Could the first manual step in the window reproduce this alongside the current automatic spread? Select Pin in the tree or view, pick the axis and enter 15 mm. Base should stay still throughout preview, playback and reopening. With a second placement of the same pin, only the picked occurrence should move. Cancel should discard the preview, and collapsing the view should restore the assembled positions without creating a design move.

This also gives #33768 a check for editing an existing view without losing a manually specified step.

🤖 Generated with ChatGPT Codex

---

# 33768 (open) Exploded views: rename a view and change its Explode amount

### What are you trying to do

Rename an exploded view, and change how far apart an existing one moves the parts, without deleting it and making a new one.

This is a follow-up to #26898. Its PR, #26942 (open), adds an **Exploded Views** folder to the Browser, where saved views can be shown, switched, collapsed and deleted. Renaming a view and changing its Explode amount were left out of that PR. [The reporter agreed they can be a follow-up](https://github.com/tangency-labs/solidcraft/issues/26898#issuecomment-7560206861), and [the code review accepted leaving them out](https://github.com/tangency-labs/solidcraft/pull/26942#issuecomment-7737672601).

What gets in the way today:

- **Rename:** a view's name can only be given when it is made. The commands are `explode.create`, `explode.show`, `explode.list` and `explode.delete`; none of them changes an existing view.
- **Explode amount:** the **Explode** slider is only in the dialog that makes a new view.

### How you imagine it working

A proposal; the UI needs a maintainer's agreement before anyone builds it:

- **Rename** in the menu of a view's row in the Exploded Views folder.
- **Edit** in the same menu, which opens the existing Exploded View dialog for that view, with its name and the Explode slider. OK changes the view and Cancel leaves it as it was.
- Both run through a command, so scripts and agents can do the same, and each is one undo step.

To decide:

1. **What the amount means for a saved view.** A view saves only each part's move, not the slider value it was made with. Edit could scale the saved moves, but then an amount of 0 would lose their directions. Or the view could save its amount next to the moves, which changes the design format.
2. **Views with moves given one by one** (`explode.create` with `moves`). Should the slider scale those too, or be offered only for automatic views?
3. **One command or two.** #3837 (steps, easing and trail lines) already proposes an `explode.edit` command that can change a view's name. Using the same command name here would fit with that.

Hiding the parts of later steps per view, also raised in #26898, is not part of this issue.

---
_Generated by [Claude Code](https://claude.ai/code)_




---

# 13048 (open) Drawings: views of an assembly's positions, overlays and exploded views (part of #860)

Part of #860 (W33, assembly views).

**Goal:** a drawing view can show an assembly as it is in a chosen configuration, position or exploded view, without changing the model. An overlay view draws a mechanism's other positions in one view, in thin phantom lines.

## What exists today
- Designs keep configurations and exploded views (`exploded` in `crates/doc/src/document.rs`); a drawing view draws the model as it is now.
- A view can show or hide components (`occurrences`, `hide`).

## The slice
- A view setting for which configuration, position or exploded view it draws, kept per view; the model's active one is never changed.
- Overlay views: one or more other positions drawn in the same view in phantom lines.
- Exploded views with their trails as an option.
- The parts list keeps its rows whatever a view shows.

## Out of scope
- Animation and motion studies.
- The UI (the ribbon button, windows and picking): @Nathan-Dane's drawing UI.

## Acceptance
- Two views of one assembly, one exploded and one not, draw differently and both survive save and reopen.
- An overlay of a hinge at 0° and 90° draws the lid twice, the second in phantom lines.
- Changing the model's active configuration doesn't change a view that names another one.
- Hostile input never panics.


## Kommentar von CamWight

Plan update (10 Nov): how a view picks an assembly's position.

A drawing view of an assembly will be able to draw it in a position of its own, in three ways:
1. **Joint values saved on the view** (E2, #14530, in progress): for example, a hinge at 90° in one view while the design and the other views stay as they are.
2. **A step of a motion study** (E2a, next): the view draws the assembly as that step places it.
3. **A named position saved in the design** (E2c, planned): one position, such as "Open", that many views can use. The design has no record for this yet, so a small record and its commands come first, in their own PR to `main`.

A view will also pick a **configuration** (E5, as planned before), so it can draw another version of the parts.

A position that can't be fully reached draws where `joint.drive` would leave the parts, the same as the design itself. A view whose position names joints the design no longer has still draws the rest, and the sheet says why.


## Kommentar von CamWight

Plan for the next slice (16 Nov): **overlays**. A view draws its assembly's other positions over it, in phantom lines. Claimed with draft #17910 into `drawings`.

- A saved view gets `overlays`: up to 8 other positions, each given the way `pose` takes one (joints with values, or a motion study step). Projected views follow their parent's overlays, as they follow `pose`.
- For each overlay, the view draws only the parts that position moves, in narrow phantom lines with visible lines only. A part has moved when its placement differs from its placement in the view's own position. Parts that stay put are drawn once.
- Each overlay reads its own copy of the design. Copies are shared by every view that draws the same position. The design never changes.
- The view's boundary grows to hold its overlays, as it grows for reference parts. The view stays centred on its own parts.
- The phantom line is ISO 128-20's type 05 (long dash, two dots). Its lengths come from Table 3: long dash 24d, gaps 3d, dots 0.5d, where d is the narrow line's width. It is the line drawings conventionally use for other positions of moving parts.
- A small fix first: the flat pattern view's bend lines (#13030) also use this line type, but with 20d dashes and 1d dots. Both will use one shared function at the Table 3 lengths.
- `drawing.view.base` and `drawing.view.edit` take `overlays`. `drawing.view.inspect` lists them with the joint values each one draws. One new drawing-format file. No UI in this slice.
- Not in this slice: shaded, section, flat and exploded views with overlays ("not supported yet"), and hiding an overlay behind the view's own parts.

The acceptance case is the hinge in the issue: at 0° with an overlay at 90°, the leaf is drawn twice, the second time in phantom lines.

## Kommentar von DevonHope

@CamWight, may I take one small UI piece of this issue? The `exploded` view setting from #13049 works through `drawing.view.base` and `drawing.view.edit`, but the view editor in the Drawing workspace has no control for it yet.

My plan is a drop-down in the view editor: "Assembled" plus the design's exploded views by name. It sends `drawing.view.edit` with `exploded`. A projected view shows "Same as parent" until it sets its own. No format or engine changes. It stays clear of your overlays work in #17910.

If you'd rather keep it in your own slices, just say so and I'll leave it. Otherwise I'll open a draft PR scoped to this picker only.


## Kommentar von CamWight

Yes please, go for it @DevonHope. A drop-down in the view editor with "Assembled" plus the exploded views by name, sending `drawing.view.edit` with `exploded`, is just the right size. "Same as parent" for a projected view until it sets its own sounds right too. It stays clear of #17910, so no clash with my overlays work. Thanks!


## Kommentar von Ajam1997

Use case for shaded exploded views in drawings: generated step-by-step assembly instructions, one shaded isometric per step with the new parts pulled out along their way in. 0.66.0 refuses a shaded view of an exploded view ("not supported yet"), so we place a second view of the new parts on the paper, offset by the projected explode vector, and recolour per exported page. A shaded exploded view, with trail lines as an option, would replace all of that.


## Kommentar von CamWight

Assembly instructions are a great example of why this is needed. Shaded exploded views are still refused today. I'll keep this issue open for them, with trail lines as an option. I don't have a date for it yet.

---

# 36554 (open) PMI: Save annotated model views with selected requirements, section cuts and visibility

### What are you trying to do

I want a front view for locating holes and a section through the bore for the machinist. Both show datum A, each shows different dimensions, and each restores the right camera and cut. Changing datum A once should update both.

An annotation plane gives text its position and reading direction. A saved view chooses what the reader sees. The two need different lifetimes.

### How you imagine it working

1. Reuse `NamedView` in `crates/doc/src/document.rs`, `view.save/apply/list` and the component Annotations folder. Add optional PMI content keyed by stable identity. Capture camera frame, projection, target, distance, roll, active plane, occurrence visibility, section references and included annotation IDs. Key plane dimensions by plane and constraint. Keep camera-only views compatible.
2. First implement membership and activation. Allow one requirement in multiple views, with an optional local layout override. Support rename, duplicate, add, move, remove and delete. The view owns only its references. Let users decide whether a newly created annotation joins the active view.
3. Use existing display states and Section Analysis for visibility, offsets, clipping side, object scope and cuts. Save references with unresolved status where necessary. Keep activation temporary per viewport. Restore the earlier camera, eyes and sections on exit or cancel. Persist changes only on explicit save.
4. Use the same typed view requests for the UI, CLI, drawings and STEP. A camera-less imported group can retain membership with incomplete status. Do not manufacture a camera or cut. Mark perspective views for explicit projection selection during drawing derivation.

### Acceptance tests

- [ ] Save Front and Bore Section with one shared datum and different dimensions. Duplicate and rename the section, then remove the datum from only the duplicate. Reopen and verify all membership and camera values.
- [ ] Change the model datum once and confirm all uses update. Delete the view and undo without deleting annotations. A missing cut reference warns without moving it.
- [ ] Apply a cut to one of two occurrences. Exit restores the previous section and hidden objects. A camera-only legacy view still applies unchanged.

### Browsing and clipping saved views

- [ ] Provide searchable named captures, previous/next, thumbnails and visible PMI counts, with camera, selected measurements and section state. Round-trip supported nested unions and intersections of clipping half-spaces, a selection box, plane side and offsets. Mark unresolved clipping expressions.
- [ ] Keep face, edge, axis and view-aligned cuts, draggable offsets and hatched drawing representations consistent. Missing cameras preserve content groups. Verify two views with different display units and a rotated subassembly.

### Implementation order

[PMI plan in #18275](https://github.com/tangency-labs/solidcraft/issues/18275#issuecomment-7951464668) · **Can start now** · **Unblocks** — #36559, #36566

Share one existing datum between Front and Bore Section. Settle stable view and membership IDs.

### Related work and references

PMI-specific extension of #18275. Reuse #3503, #5307, #14555 and PR #36393 for general display and clipping. Coordinate with #34668 and #34688. See [ISO 16792](https://www.iso.org/standard/73871.html), [ASME Y14.41](https://www.asme.org/codes-standards/find-codes-standards/y14-41-digital-product-definition-data-practices) and [CAx-IF PMI v4.1](https://www.mbx-if.org/home/wp-content/uploads/2024/06/rec_pracs_pmi_v41.pdf) §9.4 and the CATIA/NX notes on saved views.

🤖 Generated with ChatGPT Codex

## Kommentar von maxwxyz

I checked two cases with SolidCraft [v0.70.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.70.0) release CLI on macOS 27.3 arm64 that matter for view identity and activation.

1. With an XY section at Z = 4 mm I saved a named camera targeting [20,15,4]. I changed the section to Z = 7 and applied that camera. `view.apply` returned target [20,15,4], while `view.status_items` still reported the section at [0,0,7]. This makes a useful compatibility check. A legacy camera should keep the 7 mm cut. An annotated capture that explicitly includes the 4 mm section should restore 4, then return to 7 on exit.
2. I saved two XY cuts with origins [30,3,10] and [30,18,10] and normal +Z. Both received plane ID 1. They clip exactly the same material, but rotating 30° about X through those two points puts the resulting planes 7.5 mm apart. A reusable plane number or equality of the clipped region cannot identify the intended reference.

For #37678 and #37679, keep the editable frame and attachment on the saved section. The annotated view can reference it by stable identity. Keep the text plane independent, and export the resolved clipping region for #36564. If a replacement is needed, show which views use that section before committing it. A useful test is to rename one cut, delete the other and reuse its old name. The affected view should report the missing reference until repaired.

🤖 Generated with ChatGPT Codex

## Kommentar von maxwxyz

## Design proposal: moving PMI between annotation planes and saved views

This comment covers the daily work around the saved list from PR #38951: change a plane, move an annotation to another plane, add it to a view, show it in several views. For review before any code.

**Short version**

- A plane says where the text lies and how it reads. A view says what you see. An annotation is on **one** plane and in **any number** of views.
- Almost everything fits the data that exists or is in PR #38951. Mostly commands and menus are missing.
- A new annotation joins the view you are working in, and the app says so.
- The position is shared by all views. Different places per view can come later.

```
 Annotation planes (where)            Named views (what you see)
 ▾ Front                              ▾ Front          camera, 3 items
    ⌀20 H7          ────────────────►    ⌀20 H7
    ⌖ ⌀0.1 A        ───────┬────────►    ⌖ ⌀0.1 A
 ▾ Top                     │             datum A
    datum A         ───┬───┼────────► ▾ Bore section   camera, 2 items
                       └───┴────────►    ⌖ ⌀0.1 A, datum A
```

### Baseline when this proposal was written

Read in the code of main at 11dfef2b8d and in PR #38951 at c07fd0b798 (24 Dec 2026).

| Task | Original baseline | Gap at that point |
|---|---|---|
| Make a plane | on an origin or construction plane, a flat face, or a standard view, with an offset | nothing |
| Choose the active plane | double-click it, or `annotation.begin {plane}`; a new annotation can also follow the view | nothing |
| Rename, hide, delete a plane | yes | nothing |
| Put a plane on another face, change its offset | no, `annotation.plane.edit` takes only `name` and `hidden` | **yes** |
| Turn the reading direction | no. RFC 0025 plans `up`, it is not in the code | **yes** |
| Move an annotation to another plane | no. The tool shows the plane but cannot change it | **yes** |
| Say which PMI a view shows | PR #38951: tick **Include PMI**, **Update to Current View** | adding or removing one item |
| One annotation in several views | PR #38951: yes, by reference | a menu for it |

### 1. Change a plane

`annotation.plane.edit {plane, set: {on?, offset_mm?, turn_deg?, name?, hidden?}, dry_run?}`

- **Offset, or another parallel face:** always allowed. Everything on the plane moves along.
- **Another direction:** a dimension on a plane measures what that plane sees, so tilting it can change values. The command refuses and lists those dimensions. Fr

---

# 37678 (closed) Section Analysis: position one cut from multiple picks, including inferred axes and centres

### What are you trying to do?

I want to hover over one bore, pick its axis, then pick the centre or axis of a second bore. **One plane should pass through both holes.** I also want to rotate about one bore or inspect a cross section at a picked point. I can construct these planes separately today. For a quick inspection I want to leave the feature tree alone.

**Tested with SolidCraft [v0.70.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.70.0) release CLI on macOS 27.3 arm64.** For two parallel ⌀8 bores along X at (Y,Z) = (10,10) and (26,20) mm, I got the same plane three ways. The existing `construct.plane` selected `two_edges` for two axes, `axis_point` for the first axis and the other rim’s centre, and `three_points` for three rim centres. Each normal was approximately (0, −0.530, 0.848).

![One tilted plane contains both bore axes in the construction example](https://github.com/user-attachments/assets/df7216ea-7120-41cc-b67a-9ad88d37af2b)

<details><summary>Tested example with two axes</summary>

```json
{"commands":[
  {"command":"solid.box","params":{"length":60,"width":36,"height":30,"body_name":"Block"}},
  {"command":"solid.cylinder","params":{"base":[-1,10,10],"axis":"X","radius":4,"height":62,"operation":"cut"}},
  {"command":"solid.cylinder","params":{"base":[-1,26,20],"axis":"X","radius":4,"height":62,"operation":"cut"}},
  {"command":"construct.axis.through_cylinder","params":{"face":{"face":[30,10,14]},"name":"BoreA"}},
  {"command":"construct.axis.through_cylinder","params":{"face":{"face":[30,26,24]},"name":"BoreB"}},
  {"command":"construct.plane","params":{"refs":[{"axis":"BoreA"},{"axis":"BoreB"}],"with":{"name":"Test"}}},
  {"command":"inspect.section","params":{"plane":"Test"}}
]}
```

</details>

### How you imagine it working

- Extend the existing **Plane** pick to show up to three references for **one** cut. Keep confirmed references visible and individually replaceable. Allow preselection. Hover previews the candidate, plane and kept side. Click accepts the highlighted reference. Only Apply starts a separate cut.
- Let a user pick datum axes directly or reveal an inferred axis on hover over a cylinder, cone or circular rim. Distinguish the rim’s centre from its axis and from the point under the cursor. Also accept datum and sketch points, vertices, midpoints, straight edges, sketch lines and planar faces. Show the candidate type and occurrence. Allow cycling or a list when targets overlap. Use exact geometry for each inference.
- A face or datum plane sets the support. A point may locate the pivot, and a line or second point can orient local X. A point alone can move an existing plane parallel through it. For an axis, distinguish **Through axis** from **Normal to axis**. Offer an off-axis point or second coplanar line to complete the former and a point along the normal direction to locate the latter.
- Two distinct parallel or intersecting lines, an axis and an off-axis centre, or three non-collinear points define a plane. Prompt for a missing reference. Explain skew lines, coincident axes, a point on the axis or collinear points in place. Keep the valid picks and previous cut. Never substitute a best fit.
- Keep the centre drag. Offer snap and local X/Y entry. **Move pivot** projects a picked point onto the cut. **Move plane through point** changes depth. After a pivot move the cut stays unchanged until a tilt. A typed angle and ring drag should use the same pivot. The normal arrow still controls depth.

**Pick order matters for clipping.** In the same CLI example reversing the two axis references gave the same geometric plane with the opposite normal. Show a kept-side preview. When editing a cut, preserve the previous side across an equivalent reorder, and keep Flip explicit. In the construction commands I also verified rejection of skew edges, repeated axes, an on-axis point for a through-axis plane and three collinear points. Reuse those diagnostics.

### Reuse and checks

Reuse the [construction choices](https://github.com/tangency-labs/solidcraft/blob/v0.70.0/crates/engine/src/cmd/construct_auto.rs) and [snap references](https://github.com/tangency-labs/solidcraft/blob/v0.70.0/crates/doc/src/construct.rs) in a read-only resolver for the existing picker and #33761 handles. Send the resulting plane to `inspect.section`. Preview must create no helper features. Check a rotated occurrence, replacing only the second pick and cancelling. Coordinate the in-plane frame with #36615 and optional persistence with #37679. Sheet cutting-line snaps are separate (#35226, #35237).

<details><summary>Why the pivot matters · single-bore comparison on v0.70.0</summary>

In a 60 × 36 × 30 mm block I cut a ⌀10 bore along X at Y = 18, Z = 10. Both the face pick below and an edge pick at `[60,18,15]` work in Plane at Angle. The resulting section plane contains the bore axis. The [section picker](https://github.com/tangency-labs/solidcraft/blob/v0.70.0/crates/ui-egui/src/dialogs.rs#L10789-L10826) currently takes planes and planar faces. The [ring centre](https://github.com/tangency-labs/solidcraft/blob/v0.70.0/crates/ui-egui/src/dialogs.rs#L10872-L10940) already moves freely along the cut. The missing step is locating it precisely.

| **Before** · Tilt about X at Y = 3 | **After** · Same tilt about the bore at Y = 18 |
| --- | --- |
| ![The cut passes above the hole](https://github.com/user-attachments/assets/3bbc1b16-c3d0-44b1-9ade-3d9d0226106d) | ![The cut opens the full length of the bore](https://github.com/user-attachments/assets/13494dad-5e85-466c-a51a-d150caa9493b) |

Both are CLI snapshots on the same release and camera, using explicit planes through Z = 10 before tilting. The second shows the target geometry available with the construction workaround.


```json
{"commands":[
  {"command":"parameters.add","params":{"name":"station","expression":"10 mm"}},
  {"command":"solid.box","params":{"length":60,"width":36,"height":30,"body_name":"Block"}},
  {"command":"solid.cylinder","params":{"base":[-1,18,"station"],"axis":"X","radius":5,"height":62,"operation":"cut","targets":["Block"]}},
  {"command":"construct.plane.at_angle","params":{"base":"XY","axis":{"face":[30,18,15],"body":"Block"},"through_axis":true,"angle":"30 deg","name":"ThroughBore"}},
  {"command":"inspect.section","params":{"plane":"ThroughBore"}}
]}
```

A 15 mm in-plane pivot shift followed by 30° tilt changes the perpendicular position by 7.5 mm. Check that the face and rim picks give the same cut.

</details>

🤖 Generated with ChatGPT Codex



---

# 37679 (closed) Section Analysis: let a saved cut follow a reference on one component and reattach it later

### What are you trying to do?

I save a section through a bore to inspect a housing. When the bore moves or the housing slides in the assembly, I want to recall a cut through the same feature. For a clearance check I also need a cut that stays fixed in assembly space.

**Tested with SolidCraft [v0.70.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.70.0) release CLI on macOS 27.3 arm64.** I drove a bore and its XY construction plane with the same parameter, saved the section, then changed that parameter from 10 to 20 mm. Showing the saved section returned Z = 10, including after saving and reopening the design. Selecting the plane again returned Z = 20. I also moved an ungrounded housing occurrence +10 mm in Z and saw the same 10 vs 20 difference for its local plane.

| **Before** · Recall the fixed section at Z = 10 | **After** · Manually select the plane again at Z = 20 |
| --- | --- |
| ![The saved cut misses the relocated bore](https://github.com/user-attachments/assets/6ace5666-8655-46c2-aeed-4a73541685ee) | ![Reselecting the plane exposes the relocated bore](https://github.com/user-attachments/assets/8dda2586-b04e-4064-bb2e-0786ed6e7f56) |

Both CLI images use the same release, updated model and isometric view. The second shows today's manual workaround.

<details><summary>Reproduce the parameter change</summary>

```json
{"commands":[
  {"command":"parameters.add","params":{"name":"station","expression":"10 mm"}},
  {"command":"solid.box","params":{"length":60,"width":36,"height":30,"body_name":"Block"}},
  {"command":"solid.cylinder","params":{"base":[-1,18,"station"],"axis":"X","radius":5,"height":62,"operation":"cut","targets":["Block"]}},
  {"command":"construct.plane.offset","params":{"name":"Bore","base":"XY","offset":"station"}},
  {"command":"inspect.section","params":{"plane":"Bore","save":"Inside"}},
  {"command":"parameters.change","params":{"name":"station","expression":"20 mm"}},
  {"command":"inspect.section.show","params":{"section":"Inside"}}
]}
```

Append `{"command":"inspect.section","params":{"plane":"Bore"}}` for the second image.

</details>

### How you imagine it working

1. Keep **Fixed** as the default. #10706 and #25762 clarified the existing copy behaviour. Add an explicit **Follow reference** choice, starting with a construction plane by feature ID and its exact occurrence path. Reuse the same reference machinery for a face or a bore axis from #37678. Which bodies are cut (#36392) is independent of what drives the plane.
2. Keep the local pivot, orientation, offset expression, side, slice and last resolved frame. Evaluate on rebuild, occurrence motion and restore. **Detach** keeps the current world cut. **Reattach** previews the replacement with the same local settings. Offer a way to keep the current world cut when changing support. Cancel restores the old binding.
3. For suppression, deletion or a split with ambiguous successors, flag the row in Analysis, identify the lost reference and offer repair. Keep the last location visibly marked as stale. Never bind to another instance by name or proximity. Block stale references from silently driving profiles or published PMI.
4. Keep a stable saved identity separate from the display name and reusable plane number. Reuse [saved sections](https://github.com/tangency-labs/solidcraft/blob/v0.70.0/crates/doc/src/saved_sections.rs) and [construction references](https://github.com/tangency-labs/solidcraft/blob/v0.70.0/crates/doc/src/construct.rs). Let #36554 reference the same saved section.

**Acceptance** — Save one of each on the example. Only the attached cut follows to Z = 20. Repeat with two instances of one part, move and rotate just the chosen one, then rename, suppress, restore, detach, reattach and undo. Verify after reopen that the other instance never becomes the source, legacy cuts stay fixed and editing a section never moves a part.

🤖 Generated with ChatGPT Codex



---

# 14695 (open) [ Feature Request/ Enhancement ] Plane along a path ( + through point ; + distance)

## Actual behavior
- to create a plane to a certain distance of a point/vertex relative to an line/edge,
there are 2 additional planes necessary this could be avoided if in the 'Plane along Path' the options 'Through point' and 'Distance' from the Offset Plane could be added.

- for normal selection => the plane is on the line between 0 and 1

- if 'Through point' is selected the plane keeps the normal vector of line/edge, but passes through that point 

- if a Distance value is specified, the plane is offset between that value from 0-1, 
  or if a point is selected, it is offset by the distance value from that point.

## Reproduction
see file

## Expected behavior
Only one plane with the function 'Plane along a path' offset from selected point

## Operation context
No command error was recorded.

The screenshot shows the current view.

<img width="1245" height="987" alt="Image" src="https://github.com/user-attachments/assets/8428c2d4-33e2-42d3-80b3-ef91893e4ae5" />

[plane_along_path.sc.zip](https://github.com/user-attachments/files/34644254/plane_along_path.sc.zip)

Thanks in advance.

## Settings and selection

Selected items (including occurrence paths):
    [
        Plane {
            name: "Plane3",
        },
    ]

Latest modeling operation:
Feature 6: "Plane3"
    {
      "type": "construction_plane",
      "plane": {
        "type": "offset",
        "base": {
          "type": "construction",
          "feature": 5
        },
        "distance": "-25 mm"
      }
    }

Failing features: none

Messages (last 3 of 3):
    14 min ago info: "Line: click points; right-click or Esc to finish"
    13 min ago info: "Click in the sketch"
    13 min ago info: "Constraint applied"

## Environment
    "SolidCraft 0.40.0-rc.3 (7001949, built 2026-11-07)\nOS: linux x86_64\nRenderer: GPU, NVA5 (Gl, Other)\nWindow: custom title bar\nDesign: Untitled (5 features, 0 bodies)"

Revision: 147
Camera:     Camera {
        target: Vec3 {
            x: 17.904863904349654,
            y: 23.389926177265924,
            z: -5.257621199096278,
        },
        yaw: -0.4780007024599483,
        pitch: 0.5365422086703874,
        roll: 0.0,
        distance: 278.42084910713925,
        fov: 0.0,
        up: Z,
    }


## Visual context
Attach the reviewed screenshot or a short example showing the problem.

Window: 1245×987 logical points; 1.00 physical pixels/point


## Kommentar von dudedagger42

**Triage by dudedagger42:** This is new. In 0.30.1 and still in 0.40.0-rc.3, Plane Along Path takes only the path and how far along it the plane sits, as a fraction of its length (0 at the start, 1 at the end, 0.5 by default). It has no point for the plane to pass through and no distance, and none of the other construction planes makes a plane square to an edge through a chosen point. The request is those two inputs on Plane Along Path.

<!-- solidcraft-triage-kit v2.26 https://github.com/dudedagger42/SolidCraft-Triage-Kit -->

---

# 36618 (open) Construction geometry along curves should support a tangent axis and control how a section turns

### What are you trying to do

A rectangular section on a curved rail needs a predictable top edge as the rail bends. I also need the tangent line at that section to aim a feature. Plane Along Path already supports fractions, tangent chains and Across or Along. A plane normal alone leaves the orientation of a noncircular section open.

### How you imagine it working

- Use a common location for a point, plane and tangent axis. Let a referenced point on an arc or spline drive that location. A plane perpendicular to a straight line through a point is already possible.
- Extend physical distance placement to Point Along Path. With a path length changing from 100 to 160 mm, 25 mm should stay at 25 mm while 25% moves to 40 mm. Plane distance and through-point placement are already requested in #14695.
- At that location, allow a construction axis along the tangent and a section oriented by the curve normal and binormal. Include the centre of curvature where defined. Make a missing tangent or zero curvature explicit.
- Preserve the chosen location and orientation on rebuild, undo and reopen. Keep current Across and Along behavior by default.

Related work in #26900 covers chaining and existing plane orientations.

### Industry references

[Creo datum axes](https://support.ptc.com/help/creo/creo_pma/r2027/usascii/part_modeling/part_modeling/To_Preselect_Datum_Axis_References.html), [Onshape Curve Point](https://cad.onshape.com/help/Content/PartStudio/plane.htm), [Fusion Point Along Path](https://help.autodesk.com/cloudhelp/ENU/Fusion-Model/files/SLD-CONSTRUCT-POINT-ALONG-PATH.htm) and [FreeCAD curve frames and curvature](https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Part_EditAttachment.html#frenet-nbt).

### A check with an exact answer

Use the first quadrant of a counterclockwise circle of radius 20 mm centered at the origin in XY, starting at (20, 0, 0). At a distance of 5π mm the point is (10√2, 10√2, 0). The unit tangent is (−1, 1, 0)/√2, the inward normal is (−1, −1, 0)/√2 and the binormal is +Z. Attach a 6 × 2 mm rectangle with a marked top edge. A square would hide a quarter turn.

Double the radius. The halfway section stays at 45° and the fixed-distance section moves to 22.5°. Check the marked edge after save and reopen. A straight extension still has a tangent but no unique curvature normal. Explain which orientation reference is used there.

🤖 Generated with ChatGPT Codex



---

# 40896 (open) Section Analysis: move the cut while looking straight at it

### What are you trying to do

I look straight at a cut and want to move it through the part, to see where a wall starts or a bore ends. That is the best view for reading a cut, but it is the one view where I can't drag it. The Distance arrow points along the view, so on screen it is only a dot.

What I can do today is turn the view, drag, and turn it back, or type a distance.

#40157 adds Look At for a section. It turns the view exactly square to the cut, so this will happen much more often.

**What happens today.** Measured with a block of 60 × 40 × 30 mm, cut at X = 20. The view is 150 mm away from the block's middle, and Distance is -20 mm before each drag.

| View | Drag | Distance afterwards |
|---|---|---|
| Isometric, parallel | 60 px along the arrow | -33 mm, as expected |
| Straight at the cut, parallel | 60 px up or to the right | -20 mm, nothing happens. The arrow is 0 px long |
| Straight at the cut, perspective | 60 px up or to the right | **-180 mm** from the second pixel on. The cut is then exactly at the viewer's eye |
| 5° beside it, parallel | 10 px one way or the other | 0 or -40 mm |
| 1° beside it, parallel | 10 px one way or the other | +80 or -120 mm |

So near the straight view one pixel moves the cut by up to 10 mm, and in perspective it jumps out of the part.

There is a second jump. If I press a little beside the arrow's tip, the distance from the pointer to the tip is added at the first pixel. At 1°, a press 9.5 px to the right of and below the tip takes Distance from -20 to -105 mm. In the isometric view it is 2 mm. On the shaft this is already evened out.

<sub>Tested build: `main` at 47d91ba1d8 (shows v0.72.0), on Linux with the app's own test window of 1280 × 720. Not tried with a real mouse, on Windows or on macOS.</sub>

### How you imagine it working

**Step 1: the arrow can be dragged from every view.** Move/Copy has this already. When one of its arrows points almost at the viewer, a short arrow is drawn in a fixed direction on the screen and can be dragged there (`HEAD_ON` in `gizmo.rs`). The Distance arrow of a section could do the same:

- Within about 10° of the view direction, the arrow is drawn towards the upper left and dragging it that way changes the distance.
- New value = value at the press + pointer travel along the arrow × millimetres per pixel.
- What the drag does is decided at the press. It doesn't change when the arrow gets longer or shorter on the way.
- The thickness arrow of a slice works the same way.

**Step 2: drag the plane itself.** While the dialog is open, a drag that starts on the see-through plane or on its cut face moves the plane along its normal. A click still selects the cut face, as in #40181. A drag that starts beside the plane is still a box selection. Dragging a face with Extrude already tells the two apart after a few pixels of travel.

| Pointer | Result |
|---|---|
| Click on the cut face | selects it (#40181) |
| Drag from the plane or the cut face | moves the plane along its normal |
| Drag from beside the plane | box selection, as today |
| Rings and centre ball | as today, ahead of the plane |
| Turning, panning and zooming the view | as today |

Step 1 stands on its own. Step 2 should follow #40181, because both decide what a press on the cut face means.

### Acceptance tests

- [ ] Looking straight at the cut, dragging the arrow 100 px at 0.25 mm per pixel changes the distance by 25 mm, in parallel projection and in perspective.
- [ ] From 0° to 90° between the arrow and the view, one pixel never moves the cut by more than 6 pixels' worth.
- [ ] A press up to 10 px beside the tip, then one pixel of movement: the distance changes by one pixel's worth.
- [ ] A press without movement changes nothing. Dragging back to the start gives exactly the start value. One drag is one undo step.
- [ ] Extrude, Offset Plane and the other tools with this arrow behave as before when it is more than 10° from the view direction.
- [ ] Step 2: a short click on the cut face selects it and leaves the distance alone. A longer drag moves the plane and leaves the selection alone.

### Questions

1. Should step 1 cover only Section Analysis, or every tool that uses the same arrow, such as Extrude and Offset Plane? I would do it once for all of them, in line with #33761.
2. Upper left = larger distance, as in Move/Copy, or always "away from the viewer"? I would keep it the same as Move/Copy.

### Related

#40895 (the handle follows the view), #39276 (plan for Inspect), #33761 (handles that work the same in every tool), #40157, #40181, #30096.

🤖 Generated with [Claude Code](https://claude.com/claude-code)


