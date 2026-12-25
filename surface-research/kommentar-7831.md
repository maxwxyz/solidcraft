The request from the last comment, connecting two model edges with a smooth 3D curve, looks covered on `main` now. I read it at `0b976da3bc` and didn't run it.

- `sketch.include_3d` brings model edges into a 3D sketch as linked curves.
- [`sketch.blend_curve3d`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_3d.rs#L86) joins an end of one with an end of the other, with G1 to G4. If a continuity is given, the curve is made again whenever the edges move.

```json
{"command": "sketch.blend_curve3d", "params": {"a": "w1.end", "b": "w2.start", "continuity": "g2"}}
```

@EmporUium, does that solve your case? What's still open from this thread, with its issue:

- a curve that belongs to no sketch: a 3D sketch without choosing a plane does the same job, see #19426 and #17140
- handles on 3D splines: #29544
- ends that stay on a curved face: #32689
- a comb to judge the result: NEW-06

If your case works, this issue could be closed in favour of those.
