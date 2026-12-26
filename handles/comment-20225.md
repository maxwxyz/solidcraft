I checked the five tools of this issue in the code of `main` (`bbf3c1b300`) and in the web app 0.73.0.

| Tool | Today | Still open |
|---|---|---|
| Plane at Angle | Turn handle if the base is an origin or construction plane, or if only an axis or a sketch line is picked (`canvas.rs:4638`) | No handle if only an edge of a body is picked, because the app then takes the face beside it as the base. None with a picked face as the base, and none with **Through the axis** |
| Plane Along Path | Done: a point on the path can be pulled (`canvas.rs:4880`) | |
| Point Along Path | Only the field Position (`tool_definitions.rs:70`) | The same point on the path |
| Tangent Plane | Only the field Angle, and only after a second pick (`tool_definitions.rs:64`) | Turn handle around the axis of the round face |
| Draft | A box for the angle, nothing to turn (`dialogs.rs:2724`) | Turn handle |

**Parting Draft** has the same gap as Draft (`dialogs.rs:2725`) and could be done with it.

**Suggestion**

- Point Along Path takes the handle of Plane Along Path as it is. That is the smallest step.
- Tangent Plane: the grip sits on an arc around the axis of the face, at the line where the plane touches. The angle counts from the reference pick, as the field does.
- Draft and Parting Draft: the grip sits where the first picked face meets the neutral plane or the parting plane. The arc lies square to that line. The taper handle of Extrude is not a good model here, it looks like a length (#10647, #2402).
- All in 5° steps, Ctrl/Cmd or Alt pulls freely. A draft angle of 1 or 2 degrees is common, so Draft should go in 1° steps like the taper of Extrude.

**Examples for checking**

| Start | Pull | Result |
|---|---|---|
| Path of 100 mm, Position 0.5 | 25 mm along the path | Position 0.75 |
| Cylinder ⌀20 mm, Tangent Plane, Angle 0 | Grip to 90° | Angle 90 deg, the plane still touches the cylinder, distance to the axis 10 mm |
| Box, Draft of one side face, 0° | Grip to 3° | Angle 3 deg, the edge on the neutral plane has not moved |

Done when these work for a new feature and in Edit Feature, Esc during a pull brings back the old angle, and a formula in the field is not replaced by a number.

These are cases 22, 23 and 29 of #33761. Tangent Plane, Point Along Path and Parting Draft are not named there. The list for all other tools is in main-issue.md.
