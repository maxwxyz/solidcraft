# Frames: a profile sketch gives its area, centroid and second moments before there is a member

Branch: `claude/sketch-section-properties`

---

## Change

When you design a beam section of your own, you want to know how stiff it is before you build anything with it: its area, its centroid and its second moments of area. SolidCraft gave these figures only for the profiles in its library. For a section you drew in a sketch, you first had to draw a path and make a frame member.

Now `frame.profile.properties` takes a sketch as well. It is a command for scripts, the command line and agents. It reads the closed profile with its holes and gives the same figures as for a library profile. It builds nothing and changes nothing in the design.

Fixes #37735 ([section properties of a closed sketch profile](https://github.com/tangency-labs/solidcraft/issues/37735)).

```json
{ "command": "frame.profile.properties", "params": { "profile_sketch": "Stock", "density": 7850 } }
```

For a 20 × 10 mm rectangle with a ⌀4 mm hole in the middle, the reply has these values (rounded here):

```json
{
  "profile_sketch": 1, "profiles": [0],
  "axes": { "centroid": [0, 0, 0], "x_axis": [1, 0, 0], "y_axis": [0, 1, 0] },
  "area": 187.433629, "centroid": [0, 0],
  "ixx": 1654.100296, "iyy": 6654.100296, "ixy": 0,
  "width": 20, "height": 10, "mass_per_m": 1.471354
}
```

What the values mean:

- `ixx` = ∫ y² dA, `iyy` = ∫ x² dA and `ixy` = ∫ x·y dA, in mm⁴, about axes through the centroid. The axes are parallel to the sketch's own x and y. `axes` gives them in world coordinates.
- `ixy` is the integral itself, not its negative. Library profiles already report it this way.
- `centroid` is measured from the sketch's origin. For a library profile it is still measured from the centre of its bounding box.

How it decides:

- `profile_sketch`, `profiles` and `exact_regions` follow the same rule as in `frame.member`. By default the section is the sketch's material: nested loops alternate, so two circles make a tube.
- If the sketch has several separate pieces, the command does not guess. It lists what to give as `profiles` for each piece, with its area and centroid: ``the profile of `Pair` is 2 separate pieces, and a section is one; pick it with `profiles`: …``. `frame.member` now gives the same message.
- A sketch with no closed profile is refused, and the message says where it is open.
- An outline that crosses itself is named, with the lines or arcs that cross, or with the spline that crosses itself. If it leaves several pieces, it is refused. If it is still one piece, such as a star drawn in one stroke, the values come with a `warning`, because `frame.member` takes that section too.

The integrals run along the sketch's own lines, arcs, ellipses and splines, not along a mesh or a polyline. They are taken about the middle of the section, so the values do not lose digits when the sketch is far from the origin.

There is one exception, and the reply's `warning` says when it applies. Where a single span of a spline crosses itself, or a spline has weights that no conic has, the sketch's own profile search gives the outline in short straight pieces. That is not new: an extrude of such a loop has these flat faces too. The values are then close, not exact.

The maths is a new function in solidcore, `cad_geom::section_moments`. `solidcraft_doc::frame::section` now calls it in place of its own copy, so library profiles, sketch sections and centroid anchors share one calculation.

One change reaches beyond frames. The check for an outline that crosses itself only knew outlines whose ends are held together by a constraint. A polyline drawn by a command away from the origin has none, although the profile search closes it. The check now joins ends at the same place, as the profile search does. So the existing warning of Extrude and Revolve, "the outline of … crosses itself", now also appears for such a sketch. The bodies they make are the same.

[#38580, second moments of area of a planar face in Measure](https://github.com/tangency-labs/solidcraft/pull/38580) is still open and is not part of this pull request. It calls `frame::section` too, and that function keeps its signature and its fields. So both share the calculation, whichever is merged first.

This pull request leaves the interface as it is. Showing the values for a sketch profile in Measure needs the rows, texts and mm⁴ units that #38580 adds. It is a small step once that one is in.

Changes a default: no

Test change: the list of keys that `frame.profile.properties` takes, in `crates/engine/tests/unit/schema/frame_tests.rs`, now has `profile_sketch`, `profiles` and `exact_regions` too, because the command takes them now. No expected value of an existing test changes.

## Validation

All of this ran on commit `0ff76a8650`, on Linux.

The expected values are worked out by hand; the derivations are in the test comments. Second moments are in mm⁴.

| Sketch | Expected | Measured |
|---|---|---|
| 20 × 10 rectangle with a ⌀4 hole (the issue's example) | Ixx 1654.100296, Iyy 6654.100296, Ixy 0 | 1654.100296, 6654.100296, 0 |
| the same at (90000, -70000) mm, and there on a slanted plane | the same | the same to the last digit |
| unequal angle, 40 × 30, 10 thick | area 600, centroid (15, 10), Ixx 40000, Iyy 85000, Ixy -30000 | the same |
| link of two lines and two R6 arcs, 30 × 12, with a ⌀4 hole | Ixx 2592 + 320π = 3597.309649, Iyy 11016 + 3236π = 21182.193827 | 3597.309649, 21182.193827 |
| ellipse with half axes 7 and 3, with a ⌀4 hole | Ixx 135.873882, Iyy 795.608339 | 135.873882, 795.608339 |
| parabola segment drawn as a cubic spline, 9 wide and 5 high | Ixx 360/7 = 51.428571, Iyy 121.5 | 51.428571, 121.5 |
| spline loop that crosses itself within one span | area 120√3 = 207.846 | 207.838, with the `warning` |

"0" means smaller than 1e-12 of the other two values.

Tests that ran (the crates outside solidcore with the `ci` profile, without debug info and with `solidcraft-doc` unoptimised, to fit into the memory of the machine):

- `cad-geom` in `solidcore/`: all 636 unit tests pass, its clippy is clean with `-D warnings`, and `scripts/ci/check_panic_sites.py` passes.
- `solidcraft-engine`: 1620 tests around frames, schemas, hostile parameters, crossings, anchors and profile picks, and 526 more around profiles, extrude, revolve and warnings. All pass.
- `solidcraft-doc`: 296 tests around frames, sections, crossings and profiles. All pass.
- `solidcraft-sketch`: 163 tests around crossings, profiles, gaps and loops. All pass.
- `cargo xtask app-geometry`, `lists`, `skills`, `mesh-decisions`, `layers`, `maths-copies`, `raw-files`, `ui-text-ids` and `licences --check` pass. `cargo fmt --check` is clean in both workspaces.

Not run here: the full test suites, clippy for the crates outside solidcore, `cargo xtask shared` and the wasm build. They are left to CI.

New tests cover the table above, a member made of the same sketch afterwards, a sketch of several pieces, picks by index and by point, open and empty sketches, outlines and splines that cross themselves, and parameters of the wrong kind. The `warning` for a spline with weights has no test of its own.

## Screenshots of the behavior (when observable)

Nothing to see in the app: this adds input and output to a command.

## Integration status

- Branch base: upstream `main` at `0b976da3bc`.
- Checked before handoff: upstream `main` at `29ae86b186`. The branch merges with it without conflicts. The tests were not repeated after that merge.
- #38580 was open and not in `main` at that time. Its head `a3e70c9934` also merges with this branch without conflicts.
