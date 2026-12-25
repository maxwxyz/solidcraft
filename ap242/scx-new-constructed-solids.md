Read solids given by construction: primitives, swept solids and Boolean trees

A STEP file can describe a solid by how it is made, for example a block minus a cylinder, or a disk swept along a line for a wire. Such files come from calculation tools, plant design and scripts. scx names these solids since the work on [427](https://github.com/tangency-labs/scx/issues/427), but builds none of them. A file that has nothing else gives no body.

SolidCraft's reader doesn't build them either. Since SolidCraft is to move to scx, the reader should be written once, here. The user's side is in {{new-step-constructed-solids}}.

## What there is in the schema

Editions 1 to 4, area "constructive solids and volumes": 42, 66, 66 and 61 record types. About 20 of them are worth building.

| Step | Records | Needs |
|---|---|---|
| 1 | `BLOCK`, `RIGHT_CIRCULAR_CYLINDER`, `RIGHT_CIRCULAR_CONE`, `SPHERE`, `TORUS`, `RIGHT_ANGULAR_WEDGE` | faces and edges from the parameters |
| 2 | `EXTRUDED_AREA_SOLID`, `REVOLVED_AREA_SOLID`, `EXTRUDED_FACE_SOLID`, `REVOLVED_FACE_SOLID`, `SWEPT_DISK_SOLID` | extrude and revolve of a bounded plane face. For the disk, a sweep |
| 3 | `BOOLEAN_RESULT`, `CSG_SOLID`, `SOLID_REPLICA`, `HALF_SPACE_SOLID`, `BOXED_HALF_SPACE` | Boolean operations |
| named only | `ELLIPSOID`, `ECCENTRIC_CONE`, `FACETED_PRIMITIVE`, spline volumes and other volumes for analysis | |

There is no public practice for them. The attributes and their meaning are in the free schema. Test files have to be written from formulas.

## Proposed

- Step 1 and 2 give an ordinary body with exact surfaces, part, name, colour and placement, like a `MANIFOLD_SOLID_BREP`.
- A half space alone isn't a body. It is used inside a tree only.
- A tree is built from the leaves. If one node fails, the whole solid goes to `skipped` with the id of that node. A partly built solid is never returned.
- The depth of a tree and the number of nodes are limited before memory is taken. A node that contains itself is a typed error.
- `scx-step` depends on the crates for Boolean operations only if that fits `layers.txt`. If not, the reader returns the tree as data and the caller builds it (see the question below).

## Checks

| Case | Expected |
|---|---|
| `BLOCK` 10 × 20 × 30 mm | 6 faces, 6000 mm³, 2200 mm² |
| `RIGHT_CIRCULAR_CYLINDER`, radius 5, height 20 | 500π = 1570.796 mm³ |
| `SPHERE`, radius 6 | 288π = 904.779 mm³ |
| `TORUS`, radii 10 and 2 | 80π² = 789.568 mm³ |
| Block minus the cylinder, inside | 6000 − 500π = 4429.204 mm³ |
| `SWEPT_DISK_SOLID`, radius 2, inner radius 1, line of 50 mm | 150π = 471.239 mm³ |
| `EXTRUDED_AREA_SOLID` of a 10 × 20 rectangle, depth 30, direction 60° to the plane | 6000 sin 60° = 5196.152 mm³ |
| Half of the block cut by a `HALF_SPACE_SOLID` through the middle, flag true and false | 3000 mm³ each, on opposite sides |
| Every row in inches | the same bodies, scaled by 25.4³ |
| A node that contains itself, and a tree of depth 100,000 | a typed error, no stack overflow |
| A solid that scx can't build beside one it can | one body, one entry in `skipped` |

## Pull requests

1. Primitives.
2. Extruded and revolved solids.
3. Swept disk.
4. Boolean trees, copies, half spaces.

They are independent of the open work on PMI. Numbers 1 and 2 can start side by side.

## Open questions

1. **May `scx-step` call the Boolean crates?** If the layers forbid it, I recommend returning the tree as data with ready leaves. The caller then runs the operations.
2. **Is this wanted before the swap of kernels?** I recommend after it. SolidCraft loses nothing by the swap here, because its reader can't do it today.

## Related

Tracker [436](https://github.com/tangency-labs/scx/issues/436), [427](https://github.com/tangency-labs/scx/issues/427) for the names in the report.
