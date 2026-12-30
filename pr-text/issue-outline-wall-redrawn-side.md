Title: Thin Extrude along a profile's outline fails when a side of the profile is drawn again

## What happens

A Thin Extrude follows the outline of a picked profile. One side of that profile is deleted and drawn again in the same place. The wall fails with ``unknown curve `c` of Path`` and has no body.

An ordinary Extrude of the same pick keeps its body. It takes the profile that shares 3 of its 4 curves and says so in a warning.

## Expected

The wall keeps to the profile too, with the same warning.

## Steps

`solidcraft-cli run steps.json --results --allow-errors` with:

```json
[
  {"command": "sketch.create", "params": {"plane": "XY", "name": "Path"}},
  {"command": "sketch.line", "params": {"points": [[0,0],[4,0],[4,6],[0,6],[0,0]], "ids": ["a","b","c","d"]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "solid.extrude", "params": {"sketch": "Path", "profiles": [0], "thin": true, "thickness": 1, "side": "inside", "distance": 10, "operation": "new", "name": "Wall"}},
  {"command": "solid.extrude", "params": {"sketch": "Path", "profiles": [0], "distance": 10, "operation": "new", "name": "Solid"}},
  {"command": "sketch.edit", "params": {"sketch": "Path"}},
  {"command": "sketch.delete", "params": {"entities": ["c"]}},
  {"command": "sketch.line", "params": {"points": [[4,6],[0,6]], "ids": ["c2"]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "inspect.measure", "params": {}}
]
```

| | Expected | Now |
|---|---|---|
| Wall | (24 - 2 x 4) x 10 = 160 mm³ | ``unknown curve `c` of Path``, no body |
| Solid | 24 x 10 = 240 mm³ | 240 mm³, with a warning |

## Cause

The wall's path comes from the picked profile, but the names of its sides come from the curve ids saved in `ThinWall::curves`. `thin_curves` in `crates/doc/src/eval.rs` refuses the wall when one of those ids is gone, also when the wall has `outline` set. A wall on a face's outline fails the same way when the face gets edges with new curve ids.

## Checked

Seen on Linux x86-64 with `solidcraft-cli` built from `828308bf74`, and the same with the change for #44879. The cause was read in the code of `828308bf74`.
