Title: Inspect: Check Body says whether a body is sound, and where it is not

## Change

A part can look right and still be broken: a face is missing, two faces run through each other, or a sliver a hundredth of a millimetre thick is left over. That often shows only later, when a fillet fails or an export is refused. Until now you had to know that `diagnostics.validation` with `prove` exists, and it only reports the first place where faces cross.

`inspect.check_body` answers "is this body sound?" for the bodies you name, or for the whole design. It is a command for scripts, AI assistants and plugins. There is no window yet. It reads only: it repairs nothing and changes nothing.

| Finding | Meaning | Counts as |
|---|---|---|
| `invalid` | the kernel's own check refuses the body, with its reason | error |
| `crossing` | an edge runs through the inside of a face (the first place found) | error |
| `open_edge` | an edge with a face on one side only | error on a body that should be closed, note on a surface body |
| `crowded_edge` | an edge that faces use more than twice | note |
| `short_edge` | an edge shorter than `tiny_mm` (default 0.05 mm) | note |

Each finding names its edge or face, a point and why it is listed. `verdict` is `sound` (nothing found), `usable` (notes only) or `errors`.

What was not checked is never called sound. A mesh body, a check that could not run and a check that was cancelled are listed in `not_checked` with the reason. `complete` is then `false`, and `verdict` is `null` unless an error was found.

All lengths and places come from the exact curves, not from a mesh. Crossing faces are found by the same kernel check that `diagnostics.validation` uses.

Small decisions, easy to change:

- An open edge is an error when the body encloses material, or when its import took it from a solid or a closed shell. Otherwise the body is a surface body and the edge is a note.
- `verdict` is `null` when the check is not complete and found no error. I did not want to say `usable` about something that was not checked.
- Each finding has a `severity`, since an open edge can be either.
- At most 200 findings are listed for one body, errors first. `findings_total` then gives the full number.
- Without `bodies`, hidden bodies are checked too. Each placed copy of a part is checked on its own, with its places in the world.

Not in this PR: narrow faces, loosely fitting edges, mesh bodies, the window.

This is step 1 of [#39289, Check Body](https://github.com/tangency-labs/solidcraft/issues/39289). Three questions from the issue are still open for the maintainers:

1. Is "Check Body" the right name, and is Inspect the right place?
2. Which limit should be suggested for a tiny edge? This PR uses 0.05 mm.
3. Should an import run the quick part by itself? This PR does not.

Part of #39289.

Changes a default: no

## Validation

The expected numbers are worked out by hand from the sizes. The loft is compared with `diagnostics.validation` instead. Measured with `solidcraft-cli`. The tests assert the same results.

| Case | Expected | Measured |
|---|---|---|
| Block 40 x 30 x 20 mm with a pad 5 x 0.01 x 5 mm joined at [10, -0.01, 10] | 4 short edges of 0.01 mm at the pad's corners, y = -0.005, `usable` | 4 short edges of 0.01 mm, y = -0.005, `usable` |
| The same block without the pad | `sound`, 0 findings | `sound`, 0 findings |
| The block with the pad, `tiny_mm` 0.005 | `sound`, 0 findings | `sound`, 0 findings |
| 20 mm cube, top face deleted | 4 open edges, 4 x 20 = 80 mm, notes, `usable` | 4 open edges, 80 mm, notes, `usable` |
| The same five faces read from a STEP file that calls them a closed solid | 4 open edges, 80 mm, errors | 4 open edges, 80 mm, 4 errors |
| Loft from a comb outline to a circle, whose faces cross | the edge, face and point `diagnostics.validation` gives | edge 47, face 17, (11.323834, 4.994688, 22.571368) from both |

More tests:

- three walls on one edge: 1 `crowded_edge` of 10 mm and 9 open edges, 90 mm in total
- cylinder, sphere, cone, torus and a cube with three rounded edges: all `sound`
- a corner moved 0.5 mm off its edges: an error with the kernel's reason
- an edge tolerance the kernel cannot check, and a mesh body: `complete: false`, no verdict
- a check cancelled at any point: `complete: false`, never `sound`
- a placed copy 100 mm along X: the findings are at the copy
- 300 short edges: 200 listed, `findings_total` 300
- a missing body, 0, a negative limit, "NaN" as text, 1.1e6 and 1e300: refused in every parameter check mode

Runs:

- bb5cf87033 (the head): `cargo fmt --check`, `git diff --check`, clippy with `-D warnings` on `solidcraft-ui-egui`, the tests that a reading runs on a copy of the design (33 passed, 2 ignored), and `cargo xtask lists`, `mesh-decisions`, `app-geometry`, `layers`, `maths-copies`, `skills`, `i18n`, `ui-containers`, `raw-files` and `ui-text-ids`. All passed.
- 6bd56508b1 (the head without one line in a test of `solidcraft-ui-egui`): the 13 tests that cover this command and 1279 schema, contract and hostile input tests of `solidcraft-engine` with `hostile_params_never_panic` (12 of the 13 are among them). None failed. Clippy with `-D warnings` and all targets on `solidcraft-doc`, `solidcraft-engine` and `solidcraft-ui-egui`: no findings.

Not run: the full test suite and the browser build.

A call that is cancelled through the session is answered with the usual "cancelled" error, like every command. `complete: false` with "the check was cancelled" is what the command itself returns. The test calls it directly.

I found no command that makes an edge with three faces, so that test builds the body by hand.

## Screenshots of the behavior (when observable)

No window changes. This is one real call and its reply, broken into lines.

The design:

```json
{"command": "solid.box", "params": {"length": 40, "width": 30, "height": 20, "body_name": "Block"}}
{"command": "solid.box", "params": {"length": 5, "width": 0.01, "height": 5, "corner": [10, -0.01, 10], "operation": "join", "targets": ["Block"]}}
```

The call:

```json
{"command": "inspect.check_body", "params": {"bodies": ["Block"], "tiny_mm": 0.05}}
```

The reply:

```json
{"verdict": "usable", "complete": true,
  "bodies": [{"body": "Block", "closed": true, "errors": 0, "notes": 4,
    "findings": [
      {"kind": "short_edge", "severity": "note", "edge": 16, "length_mm": 0.01, "at": [10.0, -0.005, 15.0], "why": "shorter than 0.05 mm"},
      {"kind": "short_edge", "severity": "note", "edge": 18, "length_mm": 0.01, "at": [15.0, -0.005, 15.0], "why": "shorter than 0.05 mm"},
      {"kind": "short_edge", "severity": "note", "edge": 20, "length_mm": 0.01, "at": [15.0, -0.005, 10.0], "why": "shorter than 0.05 mm"},
      {"kind": "short_edge", "severity": "note", "edge": 21, "length_mm": 0.01, "at": [10.0, -0.005, 10.0], "why": "shorter than 0.05 mm"}
    ]}]}
```

## Integration status

Built on upstream `main` 47d91ba1d8, which was still the newest `main` when this was checked. No conflicts. The checks above ran on that base.
