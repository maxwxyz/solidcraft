# A copied component's joint origin on a construction plane or axis stays on the original

Found while fixing published references (#44937). Not changed there.

## Steps

1. Make a component `Part` with a box, and in it a construction plane `Above`, 25 mm over XY.
2. Make a joint origin `Mount` on `Above`.
3. Paste `Part` as a new component (Paste New).
4. Join another part to the copy's joint origin `Mount (2)`.

As a command script:

```json
[
  {"command": "component.create", "params": {"name": "Part", "grounded": false}},
  {"command": "solid.box", "params": {"length": 10, "width": 10, "height": 10, "corner": [0, 0, 0], "operation": "new_body", "body_name": "Cube"}},
  {"command": "construct.plane.offset", "params": {"base": "XY", "offset": 25, "name": "Above"}},
  {"command": "component.activate", "params": {"component": 0}},
  {"command": "joint.origin", "params": {"name": "Mount", "occurrence": "Part:1", "plane": "Above"}},
  {"command": "component.paste_new", "params": {"component": "Part"}},
  {"command": "component.create", "params": {"name": "Tool", "grounded": false}},
  {"command": "component.activate", "params": {"component": 0}},
  {"command": "joint.create", "params": {"name": "J", "type": "rigid", "a": "Mount (2)", "b": {"occurrence": "Tool:1", "point": [0, 0, 0]}}}
]
```

## What happens

Pasting reports nothing (`notices` is empty). The joint fails: `unknown construction plane is not on this component (occurrence 6)`. The same joint on the original's `Mount` works.

## What should happen

The copy's joint origin is on the copy's own plane.

## Cause

`copied_snap` in `crates/engine/src/cmd/component_clone_assembly.rs` gives the copy new ids for the alignment, the sketch and the faces of an origin, but not for the construction plane or axis it is on. The joints inside a copied subassembly go through the same function. `copied_published_snap` in the pull request for #44937 does it for published references and can be used for both.

## Tested

Run with `solidcraft-cli` on Linux, with the script above, at `f7cc52b4b3` (upstream main of 30 December 2026) and at `9bf1362a15` (the pull request for #44937 on that base). Both give the same error. Not run on a newer main. The steps in the window were not run, the script uses the same commands.

Read in the code, not run: a joint origin on a construction axis, and the joints inside a copied subassembly.
