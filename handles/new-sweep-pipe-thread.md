# Sweep, Pipe and Thread: handles for twist, end scale, diameter and length

Part of the [list of all handles](main-issue.md).

## What I want to do

I twist a profile along a path and watch how it turns. I pull a pipe thicker. I pull a thread to the length I need.

## Today

Checked in the web app 0.73.0.

| Tool | In the model | Where in the code |
|---|---|---|
| **Sweep**, **Surface Sweep** | Nothing for Twist and End Scale | `dialogs_sweep.rs:235`, `dialogs_surface.rs:908` |
| **Pipe** | A box for Diameter at the middle of the path, no arrow | `tool_definitions.rs:19` |
| **Thread** | Nothing | `dialogs_dense.rs:2353`, `dialogs_thread.rs:1282` |

## Suggested behaviour

| Tool | Field | Handle |
|---|---|---|
| Sweep, Surface Sweep | Twist | Turn handle around the path, at its end. It counts full turns: 370° stays 370°, it does not become 10°. The field allows up to 4 turns each way. |
| Sweep, Surface Sweep | End Scale | Square grip at the corner of the end profile. Away from the path makes it larger. |
| Pipe | Diameter | Arrow from the wall outwards, at the start of the path |
| Pipe, type tube | Wall | Arrow from the outer wall inwards, second colour, at the same place |
| Thread, extent Length | Length | Arrow along the axis at the end of the thread |
| Thread | Offset | Arrow along the axis at the start of the thread, second colour |

With the extent Full or Up to, a thread has no Length arrow, because the length comes from the face.

If the sweep follows rails, the rails decide the size and the turn. Then there is no handle for a value that has no effect.

![Square grip for a factor and turn handle for the twist](images/scale-sweep.png)

## Examples

| Start | Pull | Result |
|---|---|---|
| Sweep of 10 × 10 mm along a straight path, Twist 0 | Grip to 90° | Twist 90 deg |
| The same, Twist 350 deg | 20° further | Twist 370 deg, no jump back |
| The same, End Scale 1 | Grip halfway to the path | End Scale 0.5, the end face is 5 × 5 mm |
| Pipe ⌀10 mm, solid, straight path of 50 mm | Wall 2 mm out | Diameter 14 mm, volume 3,927.0 → 7,696.9 mm³ |
| Thread, Length 10 mm | End 5 mm further | Length 15 mm |
| Thread, Offset 0 | Start 2 mm | Offset 2 mm |

## Done when

- The examples give these numbers, for a new feature and in Edit Feature.
- On a closed path, where start and end lie on each other, the handles stand at the start and can still be told apart.
- The Wall arrow stops before the inside closes.
- A long modelled thread does not have to follow live. Arrow and number do.
- A field with just a parameter name changes the parameter. A formula has no handle.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600.

## Fits into

Cases 74 (Sweep), 82 (Surface Sweep), 81 (Thread) and 29 (Pipe) of #33761. Case 74 also asks for a turn count that does not jump, and to check reversed paths and rails first.

Pipe Diameter is one straight arrow and can start now. Twist, Thread and Wall come next. The square grip for End Scale should be the shared mark of #34576, together with [Scale](new-scale-handles.md).

Neighbour: #33748 asks for a start and an end along the path in Sweep. If it comes, these are two diamonds on the path.
