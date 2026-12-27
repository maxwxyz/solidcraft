Title: A picked cut face stays selected on the wrong side of a slice after Edit Feature moves the slice

## What happens

Section Analysis shows a slice that follows a construction plane, and one of its two cut faces is picked. Edit Feature then moves that plane by exactly the thickness of the slice. The slice moves, but the pick stays where it was. It now names the slice's other cut face, on the opposite side.

After any other distance the pick is let go, and it is let go as well when the same change is made through the parameter.

## Steps

1. Make this design. The section is a slice 10 mm thick around the plane "Mid", so its cut faces lie at Z 5 and Z 15.

```json
[
  {"command": "parameters.add", "params": {"name": "station", "expression": "10 mm"}},
  {"command": "solid.box", "params": {"length": 60, "width": 40, "height": 40, "body_name": "Block"}},
  {"command": "solid.cylinder", "params": {"base": [30, 20, 20], "axis": "Z", "radius": 10, "height": 20, "operation": "cut", "targets": ["Block"]}},
  {"command": "construct.plane.offset", "params": {"name": "Mid", "base": "XY", "offset": "station"}},
  {"command": "inspect.section", "params": {"plane": "Mid", "follow": true, "slice": 10, "save": "Slice"}}
]
```

2. Click the upper cut face, at Z 15.
3. In the history, edit "Mid": type 20 mm as the distance and press OK. The cut faces now lie at Z 15 and Z 25.

## Expected

The pick is let go, because the cut face it named has moved. That is what happens after a move of 8 mm, and what the code says it does: "A pick never points at another cut" (`let_go` in `crates/engine/src/cut_face.rs`).

## Actual

The pick stays at Z 15, which is now the lower cut face. Measured with `inspect.measure`:

| | Before | After Edit Feature |
|---|---|---|
| Cut faces of the slice | Z 5 and Z 15 | Z 15 and Z 25 |
| Selection | cut face at Z 15, the upper one | cut face at Z 15, the lower one |
| Measured centre | (30, 20, 15) | (30, 20, 15) |
| Measured area | 2400 mm² | 2400 mm² |
| Y direction of the measured face | (0, 1, 0) | (0, -1, 0): the face looks the other way |

The upper cut face has the 20 mm hole in it now, so its area is 2400 - 314.16 = 2085.84 mm². Anyone who goes on with the selection gets the values of the other face.

The other cases, each in the running app:

| Change | Pick |
|---|---|
| Slice moved by 10 mm, its thickness, with Edit Feature | **stays, on the other cut face** |
| Slice moved by 10 mm with `parameters.change` | let go |
| Slice moved by 8 mm with Edit Feature | let go |
| Plane without a slice moved by 10 mm with Edit Feature | let go |

## Pictures

- `section-face-before.png`: the upper cut face is picked.
- `section-face-after.png`: after Edit Feature. The upper cut face is not picked, and the lower edge of the slice shows the selection colour.
- `section-face-after-below.png`: the same from below. The lower cut face is the one selected.

## Where it comes from

A command that runs directly ends in `Session::execute`, which calls `drop_moved_cut_faces` (`crates/engine/src/lib.rs:6857`). The OK of a feature window works on a copy of the design instead. The copy has no section, so nothing is let go there. The result is taken over by `Session::accept_computed` (`crates/engine/src/lib.rs:8588`), which takes the selection from the copy (line 8840), then moves the cuts that follow a reference (line 8864), and does not call `drop_moved_cut_faces`.

The window looks once a frame for picks that no longer lie on a cut (`drop_gone` in `crates/ui-egui/src/cut_face.rs`). That is what lets go of them after 8 mm. After exactly one thickness the old point lies on the other cut face, so the pick passes.

The same shows without the window: with the parameter changed by `compute_commands` on a copy and taken over with `accept_commands`, the pick is still there after 10 mm, after 8 mm and for a plane without a slice, and also when the lower cut face is picked and the slice moves down by its thickness. With the same change made by `execute` it is let go in all four cases.

Everything else that is taken over by `accept_computed` should behave the same, for example Update Links. That is read in the code, not tested. A regression test fits beside the tests of cut faces in `crates/engine/src/tests.rs`: pick, change the parameter with `compute_commands` on a copy, `accept_commands`, and expect an empty selection.

## Version

`main` at `5241b501ba` merged into the branch of #41537 (`e6b131ee8f`), Linux, software rendering. The branch changes `cut_face.rs` and `lib.rs`, but not the steps named above, which are the same on `main`; the line numbers are those of `main`. Plain `main` was not built. In release 0.73.0 it can't happen: cut faces can't be picked there, and sections follow nothing.
