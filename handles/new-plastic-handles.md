# Plastic tools: pull width, diameter, thickness and catch in the model

Part of the [list of all handles](main-issue.md).

## What I want to do

I set a boss or a snap fit on a face and size it by pulling. The height already has an arrow. For everything else I go back to the window.

## Today

Boss, Rest and Lip have an arrow for Height, Snap Fit for Length (`dialogs_plastic.rs:94`). With **Placement handles** on, Boss, Rest and Snap Fit also have a marker for the position, and Snap Fit has a ring for the catch direction. All other sizes are only in the window (`dialogs_plastic.rs:165` to `262`). Checked in the web app 0.73.0.

## Suggested behaviour

| Tool | Field | Handle |
|---|---|---|
| Boss | Diameter | Arrow from the side outwards |
| Boss | Hole Diameter, Hole Depth | Arrows as in Hole. Hidden while the field is empty, which means no hole |
| Rest, round | Diameter | Arrow from the side outwards |
| Rest, rectangle | Width, Length | Arrows on two sides, second colour for Length |
| Lip | Width | Arrow across the rim, from the edge that is chosen under Rim Edge |
| Snap Fit | Width, Thickness | Arrows on the side and the back of the arm |
| Snap Fit | Catch Depth | Arrow at the tip, in the catch direction |
| Snap Fit | Catch Length | Arrow at the tip, along the arm |

Draft Angle, Root Fillet, the ribs of a boss, Wall Thickness, Clearance and Base Height stay in the window. The draft and the clearance often come from the plastic rule.

Snap Fit gets five arrows and is small. If two grips are closer than 24 px, Length, Thickness and Catch Depth stay and the others come back after zooming in.

## Examples

| Start | Pull | Result |
|---|---|---|
| Boss ⌀8 × 10 mm, no hole, draft 0° | Side 1 mm out | Diameter 10 mm, volume of the boss 502.7 → 785.4 mm³ |
| Rest, rectangle 10 × 20 × 5 mm, solid, draft 0° | One side of the width 2 mm out | Width 14 mm, still centred, volume 1,000 → 1,400 mm³ |
| Lip, Width 1 mm, Height 2 mm | 0.5 mm | Width 1.5 mm, Height still 2 mm |
| Snap Fit, Catch Depth 1 mm | 0.5 mm in the catch direction | Catch Depth 1.5 mm, the arm is unchanged |

## Done when

- The examples give these numbers, for a new feature and in Edit Feature.
- An empty field that takes its value from the rule stays empty until its own handle is pulled.
- Changing the catch direction turns the catch arrows with it.
- A field with just a parameter name changes the parameter. A formula has no handle.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600.

## Fits into

Cases 1 (Rest), 2 (Boss, Snap Fit) and 29 (Lip) of #33761. Cases 1 and 2 are mostly about where the part stands on the face. This issue is about its size.

Order: Boss and Rest, Lip, Snap Fit. The diameter arrow is the same as in Hole and in Cylinder (#41195), so one of these should come first.
