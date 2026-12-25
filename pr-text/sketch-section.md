# Frames: a profile sketch gives its area, centroid and second moments before there is a member

Branch: `claude/sketch-section-properties`

---

## Change

When you design a beam section of your own, you want to know how stiff it is before you build anything with it: its area, its centroid and its second moments of area. SolidCraft gave these figures only for the profiles in its library. For a section you drew in a sketch, you first had to draw a path and make a frame member.

Now `frame.profile.properties` takes a sketch as well. It is a command for scripts, the command line and agents. It reads the closed profile with its holes and gives the same figures as for a library profile. It builds nothing and changes nothing in the design.

Fixes [#37735, section properties of a closed sketch profile](https://github.com/tangency-labs/solidcraft/issues/37735).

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
- An outline that crosses itself is named, with the lines or arcs that cross. If it leaves several pieces, it is refused. If it is still one piece, such as a star drawn in one stroke, the values come with a `warning`, because `frame.member` takes that section too.

The integrals run along the sketch's own lines, arcs, ellipses and splines, not along a mesh or a polyline. They are taken about a point of the section, so the values do not lose digits when the sketch is far from the origin.

The maths is a new function in solidcore, `cad_geom::section_moments`. `solidcraft_doc::frame::section` now calls it in place of its own copy, so library profiles, sketch sections and centroid anchors share one calculation.

[#38580, second moments of area of a planar face in Measure](https://github.com/tangency-labs/solidcraft/pull/38580) is still open and is not part of this pull request. It calls `frame::section` too, and that function keeps its signature and its fields. So both share the calculation, whichever is merged first.

This pull request leaves the interface as it is. Showing the values for a sketch profile in Measure needs the rows, texts and mm⁴ units that #38580 adds. It is a small step once that one is in.

Changes a default: no

Test change: the list of keys that `frame.profile.properties` takes, in `crates/engine/tests/unit/schema/frame_tests.rs`, now has `profile_sketch`, `profiles` and `exact_regions` too, because the command takes them now. No expected value of an existing test changes.

## Validation

DRAFT: not filled in yet.

## Screenshots of the behavior (when observable)

Nothing to see in the app: this adds input and output to a command.

## Integration status

DRAFT: not filled in yet.
