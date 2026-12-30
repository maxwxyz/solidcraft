Title: Thin Extrude along a profile's outline moves to another profile when an earlier one is deleted

## What happens

A Thin Extrude that follows the outline of a picked profile stores the profile by its number in the sketch. When a curve loop that comes before it is deleted, the numbers move up:

- With another profile after it, the wall silently moves to that one.
- Without one, the feature fails with `unknown profile 1 of Path`.

An ordinary Extrude of the same pick stores the profile by its curves and keeps it.

## Expected

The wall stays on the outline of the profile that was picked, as an ordinary Extrude does.

## Steps

`solidcraft-cli run steps.json --results` with:

```json
[
  {"command": "sketch.create", "params": {"plane": "XY", "name": "Path"}},
  {"command": "sketch.line", "params": {"points": [[10,0],[12,0],[12,3],[10,3],[10,0]], "ids": ["a","b","c","d"]}},
  {"command": "sketch.rectangle.two_point", "params": {"p0": [20,0], "p1": [24,6]}},
  {"command": "sketch.rectangle.two_point", "params": {"p0": [40,0], "p1": [50,20]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "solid.extrude", "params": {"sketch": "Path", "profiles": [1], "thin": true, "thickness": 1, "side": "inside", "distance": 10, "name": "Wall"}},
  {"command": "inspect.measure", "params": {}},
  {"command": "sketch.edit", "params": {"sketch": "Path"}},
  {"command": "sketch.delete", "params": {"entities": ["a","b","c","d"]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "inspect.measure", "params": {}}
]
```

| | Wall along | Volume |
|---|---|---|
| Before the first rectangle is deleted | the rectangle at x = 20 to 24 | 160 mm³ |
| After | the rectangle at x = 40 to 50 | 560 mm³ |

Without the third rectangle the last step reports `unknown profile 1 of Path` and there is no body.

## Cause

`FeatureKind::Extrude` in `crates/doc/src/document.rs` marks its `profiles` with `when = thin.is_none()`, so `stable_profiles` in `crates/engine/src/cmd/features.rs` skips them for every thin extrude. That was right while a wall only followed curves. Since #29484 a wall with `outline` reads its profiles. The condition `thin.as_ref().is_none_or(|t| t.outline)` covers both. #44441 uses it for Revolve and Sweep.

The number already stored in a saved design is not converted by this.

## Checked

Seen on Linux x86-64 with `solidcraft-cli` built from `4ef038ed4f` plus the unrelated commits of #44748: both runs above. The cause was read in the code of `4ef038ed4f`.
