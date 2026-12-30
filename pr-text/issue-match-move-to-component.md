Title: Surface Match: moving a matched surface to another component is refused with "moving would shift the body"

**What happens**

A surface is matched to a neighbour with Surface Match, and its component is then moved. Moving all of its features to another component is refused, although every feature the surface depends on is moved with it:

> invalid parameters for `component.move_features`: moving would shift the body Cap, which SurfaceExtrude1 makes

Whether it is refused depends on the distance the component was moved and on the continuity of the match. The same features without the match could be moved in all four cases below.

**What should happen**

The features move, and the matched surface stays where it is shown.

**Steps**

1. Make a component and draw two open lines in it, on a plane whose normal is Y. Extrude each by 30 mm to a surface, `Cap` and `Next`. They share the edge at x = 0, z = 20.
2. Surface Match: `Cap` to that edge of `Next`, G1.
3. Move the component by 7 mm along Z.
4. Make the root component active, select all five features and move them to the root component.

As a command script for `solidcraft-cli run`:

```json
[
  {"command": "component.create", "params": {"name": "Part", "activate": true, "grounded": false}},
  {"command": "sketch.create", "params": {"plane": {"origin": [0, 0, 0], "x_dir": [0, 0, 1], "y_dir": [1, 0, 0]}, "name": "Section"}},
  {"command": "sketch.line", "params": {"points": [[14, 14], [20, 0]]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "surface.extrude", "params": {"sketch": "Section", "curves": ["l1"], "distance": 30, "body_name": "Cap"}},
  {"command": "sketch.create", "params": {"plane": {"origin": [0, 0, 0], "x_dir": [0, 0, 1], "y_dir": [1, 0, 0]}, "name": "Two"}},
  {"command": "sketch.line", "params": {"points": [[20, 0], [20, -15]]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "surface.extrude", "params": {"sketch": "Two", "curves": ["l1"], "distance": 30, "body_name": "Next"}},
  {"command": "surface.match", "params": {"body": "Cap", "target": "Next", "edges": [[0, 15, 20]], "order": "g1"}},
  {"command": "occurrence.move", "params": {"occurrence": "Part:1", "translate": [0, 0, 7], "space": "world"}},
  {"command": "component.activate", "params": {"component": 0}},
  {"command": "component.move_features", "params": {"features": ["Section", "SurfaceExtrude1", "Two", "SurfaceExtrude2", "Match1"], "component": "root"}}
]
```

**Which moves are refused**

| Component moved by (mm) | no match | G1 | G2 | G3 |
|---|---|---|---|---|
| 0, 0, 7 | moves | refused | refused | refused |
| 50, 0, 7 | moves | refused | refused | moves |
| 50, 0, 0 | moves | refused | moves | moves |
| 0, 10, 0 | moves | moves | moves | moves |

**Where it may come from**

Not proven. The message is given where the bodies before and after the move are compared (`displaced_body` in `crates/engine/src/cmd/component_move_features.rs`). The match is computed again in the new frame, so the comparison may take small numerical differences of the rebuilt face for a shift.

**Version**

main at `838ec51f497287ec03b78cdeb81dac04f5c0b880`, `solidcraft-cli` built with the `ci` profile, Linux x86-64. Release v0.78.0 was not tested.
