Tessellated solids, shells and faces are in, so this stays closed. One group from the same part of the schema has no issue yet: **curved triangles and the mesh kinds of Edition 4**, 17 record types.

| Records | Since | What they are |
|---|---|---|
| `CUBIC_BEZIER_TRIANGULATED_FACE`, `CUBIC_BEZIER_TESSELLATED_EDGE`, `CUBIC_TESSELLATED_CONNECTING_EDGE` | Edition 2 | triangles with 10 control points each, so a mesh with few triangles is still smooth |
| tessellated and hybrid B-rep kinds | Edition 4 | solids whose faces are partly exact and partly meshes |

Today they are refused by name, which is fine as a first answer. No public practice covers them, and I know of no public test file.

**If someone sends one**, a small step would help: read the curved triangle as a cubic Bézier triangle, split it until it is within a given distance, and return the normal `TriMesh` together with that distance. A mesh face in a hybrid solid can come back as a mesh, linked to the solid, with a warning that the solid isn't exact as a whole.

Checks: a control net that is flat gives one flat triangle with the exact area. A net for an eighth of a sphere is within the stated distance at 100 points. A point index of 0 or beyond the list is a typed error.

I don't propose a new issue before a real file exists. The user's side is noted in [SolidCraft 36644](https://github.com/tangency-labs/solidcraft/issues/36644).
