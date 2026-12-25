# Scale about a corner or face of another part uses the wrong point when that part was moved

## What happened

I scale a body in one part and pick a corner of a body in another part as the **Base point**. The other part was moved after it was made. The field shows the right position, but the body scales about a different point. There is no message.

The wrong point is where the corner would be if the other part had never been moved. In the example the corner stands at x = 160, and the plate scales about x = 60.

It is the same for a flat face, a round face, a round edge and a sketch point of the other part. I tried the corner in the window and by command, the others by command only.

**Expected:** the picked corner stays where it is seen, and the plate grows away from it.

**Actual:** the plate grows about a point 100 mm away from the corner, as far as the part was moved.

## Steps to reproduce

1. Make a component "Post part" with a box of 10 x 10 x 20 mm, its corner at (60, 0, 0).
2. Activate the root. Move the component by 100 mm in X and capture the position. The corner now stands at (160, 0, 0).
3. In the root, make a box "Plate" of 40 x 30 x 10 mm with its corner at the origin.
4. Start **Scale**, pick the plate, and set the scale factor to 2.
5. Click **Base point**, then a corner of the post.

The preview already shows the plate in the wrong place.

![Scale with a corner of the moved post as base point: the field says 160, the plate is scaled about 60](images/scale-other-part.png)

## Script that shows the problem

`solidcraft-cli run repro.json --results`, with this `repro.json`:

```json
{"commands":[
 {"command":"component.create","params":{"name": "Post part", "grounded": false}},
 {"command":"solid.box","params":{"length": 10, "width": 10, "height": 20, "corner": [60, 0, 0], "body_name": "Post"}},
 {"command":"component.activate","params":{"component": "root"}},
 {"command":"occurrence.move","params":{"occurrence": "Post part:1", "translate": [100, 0, 0], "capture": true}},
 {"command":"solid.box","params":{"length": 40, "width": 30, "height": 10, "operation": "new", "body_name": "Plate"}},
 {"command":"solid.scale","params":{"bodies": ["Plate"], "factor": 2, "about": {"vertex": [160, 0, 0]}}},
 {"command":"inspect.measure","params":{}}
]}
```

A scale by 2 about a base point `b` puts a point `p` at `2p - b`. The plate spans x 0 to 40, y 0 to 30, z 0 to 10 before, so its lowest corner lands on `-b`. This gives the expected values below, and the point that was really used.

| Base point picked | Stands at | Plate expected (x, y, z) | Plate measured (x, y, z) | Point really used |
|---|---|---|---|---|
| corner of the post (the script) | (160, 0, 0) | -160 to -80, 0 to 60, 0 to 20 | -60 to 20, 0 to 60, 0 to 20 | (60, 0, 0) |
| top face of the post, its centre | (165, 5, 20) | -165 to -85, -5 to 55, -20 to 0 | -65 to 15, -5 to 55, -20 to 0 | (65, 5, 20) |
| corner of the post, part turned by 90° about Z and then moved by 100 mm | (100, 60, 0) | -100 to -20, -60 to 0, 0 to 20 | -60 to 20, 0 to 60, 0 to 20 | (60, 0, 0) |

The volume is right in every case (96000 mm³). Two checks give the expected result:

- The same script with `"origin": [160, 0, 0]` instead of `"about"` puts the plate at x -160 to -80.
- With the post made at (60, 0, 0) and not moved, a scale about that corner is right.

It makes no difference which part is active. It also happens when the scaled part was moved and the other one was not: with the plate moved by 30 mm and the post left at (60, 0, 0), the point used is x = 70.

## SolidCraft version and OS

- 0.72.0-nightly.20261225.242.1, built from `main` at `26dd4cd04878110bbf05d4eab7637044f6b9e783`, unchanged. All numbers and the picture are from this build.
- 0.72.0 (release) gives the same numbers.
- Ubuntu 24.04.5 LTS, x86_64

The code that reads this point is the same on `main` at `47d91ba1d84e0b78e2f288ce1e6621805e85f92a`.

## Where it comes from

Line numbers are for `47d91ba1d8`.

- `crates/engine/src/frames.rs:227` takes the pick into the frame of the body it lies on, so the saved reference has the post's own coordinates.
- `scale_point` in `crates/doc/src/construct.rs:1022` finds the corner again and returns it in those coordinates.
- `crates/doc/src/eval.rs:40313` uses this point for the scaled bodies as if it were in their frame. Nothing converts it from one part to the other.

Move about an edge has the same situation and does convert it (`move_turn_line` in `crates/doc/src/eval.rs:41442`).

A fix changes where bodies land in designs that already have such a Scale, so saved ones need to keep their result. #40476 adds a saved marker (`placed`) for this. It uses it for construction points and the middle of an edge, which are new there as base points, and leaves the cases in this issue as they are. The same marker could cover them.

## Other tools

I tried the same two parts with other tools on the same build:

| Tool | Reference on the moved part | Result |
|---|---|---|
| Move, turned about an edge | edge | right |
| Circular Pattern | edge, round face | right |
| Mirror | flat face | right |
| Split Body | flat face as the tool (post moved by -40 mm instead, so that the face cuts the plate) | right |
| Replace Face | flat target face | **wrong, the same way** |

Replace Face: the plate's face at x = 40 should go to the post's face at x = 160. It goes to x = 60. The target is saved as a plane in the post's own coordinates (`crates/engine/src/cmd/features_more.rs:845`) and read as one in the plate's (`crates/doc/src/eval_more.rs:127`). To see it, replace the `solid.scale` line of the script by:

```json
 {"command":"solid.replace_face","params":{"faces": [[40, 15, 5]], "target_face": [160, 5, 10]}},
```

I have not checked other tools.
