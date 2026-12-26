Title: Inspect: Check Body finds faces too narrow to use and edges that lie off their faces

## Change

`inspect.check_body` answers "is this body sound?". It is a command for scripts, AI assistants and plugins. Until now it found short edges, but not the thin faces between them. A pad that stands out by a hundredth of a millimetre has four side faces 0.01 mm wide. They are valid, and nothing named them. They cause trouble later, in fillets, meshes and tool paths.

The command now reports two more things, both as notes:

| Finding | Meaning | Limit |
|---|---|---|
| `narrow_face` | no circle of this diameter fits on the face | `tiny_mm`, default 0.05 mm, the same limit as for a short edge |
| `loose_edge` | a point of the edge lies further than this from one of its faces | `tolerance_mm`, new, default 0.01 mm |

**Narrow faces.** The largest circle that fits on the face decides, not the area. A face of 0.01 x 100 mm has more area than a good patch of 0.9 x 0.9 mm. The first is listed, the second is not. Round, bent and twisted faces count in the same way, for example the band round a disc 0.01 mm high. The finding gives `width_mm`, `length_mm` (the exact area divided by the width) and the centre of the circle.

**Loose edges.** An imported body can have edges that do not lie exactly on their faces. The finding gives the largest distance (`gap_mm`), the face and the point. The distance is measured at points along the edge, each to the exact face. What lies between two points is not seen. The reply says so: `sampled` lists `loose_edge`.

Everything is measured on the exact faces and edges, not on a mesh. A face or an edge that cannot be measured is in `not_checked` with the reason. Then `complete` is `false`, and the body is never called sound.

The faces of rounds, threads and sweeps are known only to within a small certified deviation. It counts against the width. On an M10 x 1.5 thread it is 0.00012 mm. Where it leaves open whether a face is narrower than the limit, the face is in `not_checked`.

How the width is measured: from a place on the edge of a face, a circle grows into the face until it touches the edge again. Where a circle as wide as the limit fits, the face is not narrow, and the search ends. For most faces this is the first circle. Otherwise the search goes along the whole edge.

Small decisions, easy to change:

- The width is measured straight through space, not along a bent face.
- The search may miss a place that is up to 5 % wider than the circle it reports. So a face up to 5 % wider than the limit can still be listed.
- A seam (where a cylinder meets itself) and the tip of a cone or the pole of a ball do not limit a face. A whole ball or a whole torus is never narrow. Every other edge limits a face, however short it is.
- One limit, `tiny_mm`, is used for short edges and narrow faces.

Builds on [#40559, the first step of this command](https://github.com/tangency-labs/solidcraft/pull/40559).

Not in this PR: mesh bodies and the window.

This is step 2 of [#39289, Check Body](https://github.com/tangency-labs/solidcraft/issues/39289).

Part of #39289.

Changes a default: no

Test change: the pad 0.01 mm thick and its placed copy now have 8 notes instead of 4, because their four narrow side faces are found too. The prism with 300 short edges has 402 notes, because its 102 faces are also under the limit of a kilometre. A body whose edge tolerance the kernel cannot check now lists a third reason in `not_checked`, for its loose edges.

## Validation

The expected numbers are worked out by hand from the sizes. Measured with `solidcraft-cli`. The tests assert the same results for all rows but the last three.

| Case | Expected | Measured |
|---|---|---|
| Block 40 x 30 x 20 mm with a pad 5 x 0.01 x 5 mm joined at [10, -0.01, 10] | 4 narrow faces, 0.01 mm wide and 5 mm long, and 4 short edges, `usable` | 4 narrow faces, 0.01 and 5 mm, 4 short edges, `usable` |
| The same with `tiny_mm` 0.005 | `sound`, 0 findings | `sound`, 0 findings |
| Rod 0.9 x 0.9 x 30 mm | `sound` | `sound` |
| Sheet 100 x 0.01 x 20 mm | 4 narrow faces 0.01 mm wide, two 100 mm and two 20 mm long | 4 narrow faces 0.01 mm wide, two 100 mm and two 20 mm long |
| Disc of radius 10 mm, 0.01 mm high | 1 narrow face, 0.01 mm wide, 2 x pi x 10 = 62.83185 mm long | 1 narrow face, 0.01 mm wide, 62.83185 mm long |
| 20 mm cube with one edge rounded by 0.02 mm | 1 narrow face, 4 x 0.02 x sin(22.5 degrees) = 0.0306147 mm wide | 1 narrow face, 0.0306147 mm wide |
| 10 mm cube from a STEP file whose top plane was moved up by 0.05 mm | the 4 edges of the top face, `gap_mm` 0.05 | the 4 edges of the top face, `gap_mm` 0.05 |
| The same, moved by 0.005 mm | no loose edge | no loose edge |
| The kernel case of a pin that overlaps its bore by 0.02 mm | the rings at the ends are 0.02 mm wide | 2 narrow faces, 0.02 mm wide |

More tests of the width, each against a formula:

- a strip, a triangle, a cross, an L, a flat ring, a band on a cylinder, a bent and a twisted strip, a cap of a ball
- a long strip with one wide place counts as wide
- a ring 628 mm long that is one nanometre narrower than the limit is listed, and one that is a nanometre wider is not
- a band 0.01 mm wide along an S
- a square, a disc and a spline patch smaller than a thousandth of a micrometre are narrow, not without a boundary
- a face with a known deviation: its width is given that much smaller, and a face too close to the limit to tell is refused
- the search stops wherever it is cancelled

More tests of the command:

- a box whose top face lies 0.05 mm above its edges: 4 loose edges, and none with `tolerance_mm` 0.06
- a mesh body, and a body with an edge tolerance the kernel cannot check: `complete: false`, no verdict
- a check cancelled at any point: `complete: false`, never `sound`
- the measurement of the faces and of the edges, stopped inside the kernel at any point: reported as cancelled, never as a face or an edge that could not be measured
- a round where two cylinders cross and an M10 x 1.5 thread: every face measured, none narrow, also with `tiny_mm` 0.001
- a placed copy 100 mm along X: the findings are at the copy
- 0, a negative limit, "NaN" as text, 1.1e6 and 1e300 for both limits: refused in every parameter check mode

I also ran the command on the results of 252 of the kernel cases in `tests/kernel-cases` (imports, surfaces, sweeps, threads, booleans, sheet metal, shells, plastic parts). Every face and every edge could be measured. No edge was called loose. 58 faces were narrow, from 0.0006 to 0.04999 mm. The replies on 095ed76ee0 and on e2a1a45894 are the same for all 252.

On a part with an M48 x 0.75 thread, 25 mm long, the whole check took 8.3 s. `diagnostics.validation` with `prove` alone took 7.9 s. Both times include building the part. They were measured on 095ed76ee0.

All of these runs are on e2a1a45894, the last code commit:

- `solidcraft-engine`: 573 tests (`check_body`, `measuring_a_body`, `schema`, `contract`, `hostile`) passed, 16 of them for this command
- `solidcore-kernel`: 48 tests (`eval::query`, `eval::outline`) passed, 20 of them for the width
- `solidcore-ops`: 49 tests (`measure`) passed
- clippy with `-D warnings` and all targets on `solidcore-kernel`, `solidcore-ops`, `solidcraft-kernel-api`, `solidcraft-kernel-solidcore`, `solidcraft-kernel` and `solidcraft-engine`: no findings
- `solidcraft-kernel` compiles without solidcore
- `cargo fmt --check` in both workspaces, `git diff --check`, `check_panic_sites.py`, and `cargo xtask lists`, `mesh-decisions`, `app-geometry`, `layers` and `skills`: passed

`cargo xtask maths-copies`, `raw-files`, `ui-containers`, `ui-text-ids` and `i18n` passed on 095ed76ee0. The two moved STEP cubes in the table were measured there too.

## Screenshots of the behavior (when observable)

No window changes. This is one real call and its reply, broken into lines. The four short edges were listed before too. The four narrow faces are new.

The design:

```json
{"command": "solid.box", "params": {"length": 40, "width": 30, "height": 20, "body_name": "Block"}}
{"command": "solid.box", "params": {"length": 5, "width": 0.01, "height": 5, "corner": [10, -0.01, 10], "operation": "join", "targets": ["Block"]}}
```

The call:

```json
{"command": "inspect.check_body", "params": {"bodies": ["Block"], "tiny_mm": 0.05}}
```

The reply, with numbers rounded to 6 places:

```json
{"verdict": "usable", "complete": true, "sampled": ["loose_edge"],
  "bodies": [{"body": "Block", "closed": true, "errors": 0, "notes": 8,
    "findings": [
      {"kind": "short_edge", "severity": "note", "edge": 16, "length_mm": 0.01, "at": [10.0, -0.005, 15.0], "why": "shorter than 0.05 mm"},
      {"kind": "short_edge", "severity": "note", "edge": 18, "length_mm": 0.01, "at": [15.0, -0.005, 15.0], "why": "shorter than 0.05 mm"},
      {"kind": "short_edge", "severity": "note", "edge": 20, "length_mm": 0.01, "at": [15.0, -0.005, 10.0], "why": "shorter than 0.05 mm"},
      {"kind": "short_edge", "severity": "note", "edge": 21, "length_mm": 0.01, "at": [10.0, -0.005, 10.0], "why": "shorter than 0.05 mm"},
      {"kind": "narrow_face", "severity": "note", "face": 6, "width_mm": 0.01, "length_mm": 5.0, "at": [12.5, -0.005, 15.0], "why": "narrower than 0.05 mm"},
      {"kind": "narrow_face", "severity": "note", "face": 7, "width_mm": 0.01, "length_mm": 5.0, "at": [15.0, -0.005, 12.5], "why": "narrower than 0.05 mm"},
      {"kind": "narrow_face", "severity": "note", "face": 8, "width_mm": 0.01, "length_mm": 5.0, "at": [12.5, -0.005, 10.0], "why": "narrower than 0.05 mm"},
      {"kind": "narrow_face", "severity": "note", "face": 10, "width_mm": 0.01, "length_mm": 5.0, "at": [10.0, -0.005, 12.5], "why": "narrower than 0.05 mm"}
    ]}]}
```

## Integration status

Built on abc1ebf707, the newest commit of [#40559](https://github.com/tangency-labs/solidcraft/pull/40559), merged in with 47f0e50396. The checks above ran on that state.
