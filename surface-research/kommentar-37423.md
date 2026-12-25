A large part of this is on `main` already. I read it at `0b976da3bc` and didn't run it:

| Wish | State |
|---|---|
| 1. Row, column or region at once | there: `row`, `column` and `region` in the `moves` of [`surface.edit_face`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/edit_face.rs#L36) |
| 2. Falloff | only in the window, through Soft selection in Form mode. A script has to give a weight per point (`form.edit_face.move`). `surface.edit_face` itself has no falloff |
| 3. Offset as an expression | there, in both commands |

So what's left is a falloff in `surface.edit_face`, for example:

```json
{"row": 3, "by": [0, 0, 2], "falloff": {"rows": 2, "shape": "linear"}}
```

- With 2 rows and a linear shape, row 3 moves by 2 mm, rows 2 and 4 by 1.333 mm, rows 1 and 5 by 0.667 mm, and rows 0 and 6 stay.
- Locked rows win over the falloff. The reply says which points were held.

One more wish that fits here: **moves that are mirrored about a plane**. Hulls, bottles and housings are symmetric, and moving the left and the right point by the same amount by hand goes wrong easily. It needs a face whose control points are symmetric, and should be refused with the largest difference if they aren't.
