Title: Surface Match: moving a matched surface to another component is refused with "moving would shift the body"

**What happens**

A surface is matched to a neighbour with Surface Match, and its component is then moved. Moving all of its features to another component is refused, although every feature the surface depends on is moved with it:

> invalid parameters for `component.move_features`: moving would shift the body Cap, which SurfaceExtrude1 makes

Whether it is refused depends on the distance the component was moved and on the continuity of the match. The same features without the match could be moved in all four cases below.

**What should happen**

The features move, and the matched surface stays where it is shown.

**Steps**

1. Make a component `Part`, not grounded, and activate it.
2. New sketch on a plane through the origin with the normal Y. Draw one line from (x 14, z 14) to (x 0, z 20). Extrude the open line by 30 mm as a surface, body `Cap`.
3. Second sketch on the same plane, one line from (x 0, z 20) to (x -15, z 20). Extrude it by 30 mm as a surface, body `Next`.
4. Surface Match: surface `Cap`, target `Next`, edge at (0, 15, 20), continuity G1.
5. Move the component by 7 mm along Z.
6. Activate the root component, select both sketches, both extrudes and the match, and move them to the root component.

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

main at `838ec51f497287ec03b78cdeb81dac04f5c0b880`, built from source, commands run without the window, Linux x86-64. Release v0.78.0 was not tested.
