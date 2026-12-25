Some new choices for these windows are proposed in other issues. They all fit your order (what, how far, shape, result, options), so it may help to leave room for them:

| Window | Row | Where it goes in your order | Issue |
|---|---|---|---|
| Boundary | Curvature allowed on all four sides | no new row, the choice per edge exists | NEW-03 |
| Boundary, Patch | **Mirror plane** in the continuity list of an edge | shape | NEW-07 |
| Sweep | **Square to faces** in Orientation, plus a pick field | shape | NEW-09 |
| Offset Surface | **Changing** distance, with a list of values | how far | NEW-11, after #34044 |
| Continuity Analysis | a second body to compare with | what you pick | NEW-01 |

On your first question: "Fullness" says what it does, better than "Crown" or "Bulge". The help text of the row could name the parameter `crown`, so that someone who reads a script finds it.

On the third: I'd let the search find Convert to Freeform under "Edit Face" and "control points". #37423 uses the first name, and someone who knows control points from other tools may type the second.
