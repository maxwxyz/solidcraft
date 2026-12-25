There are now three ways to shape a face freely, and they overlap. This is how I read them on `main` at `0b976da3bc` (not run):

| | Forms | T-spline Surface | Convert to Freeform / Edit Face |
|---|---|---|---|
| Starts from | a primitive, a pipe, one CAD face | a grid, a hole to fill, a face to replace | one face of a body |
| You move | points, edges and faces of a cage | control points, refined where needed | the control points that the face has |
| Shape of the net | any, also closed bodies and branches | mostly a grid, with star points | fixed |
| Result | fitted CAD faces, with a tolerance | T-spline converted to CAD faces | the same face, moved |
| Meets its neighbours | matched edges, G0 to G2 | attached sides, G0 to G2 | locks on its sides, G0 to G2 |
| Good for | a whole housing, handle or bottle | one difficult area in an existing model | a small correction |

A short text like this in the guide would help, because the names don't say when to use which.

Three gaps on the way from CAD to a Form and back:

1. **From a body to a cage.** Form Surface takes one face. Several connected faces, such as the top of a housing with its rounds, can't become one cage. A first step could be a sheet whose faces form a regular grid and meet smoothly.
2. **Seams at star points** after Finish. #23996 has a plan with numbers.
3. **How far the result is off.** Finish reports it as a number. Colours on the surface would show where to refine, see NEW-12.

Would a check for the whole way back be useful as an acceptance case? For example: cut a hole through a finished Form, add a fillet, change the cage. The hole and the fillet must follow, or the message must name the pick that is lost.
