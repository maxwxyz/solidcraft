# Title

Tolerance study: a measure can be read at the end of a chain of moves and turns, in a plane or in space

# Body

## Change

A tolerance study works out how far a gap can move when every part is somewhere within its drawing limits. Until now a study could only add up lengths. Where parts are turned against each other, a small angle moves a distant point a long way, and a sum misses it.

`tolerance.study.evaluate` now also takes a `chain`: a list of steps from a base to the measured point. A `move` goes along x, y or z, a `turn` turns about one axis by the right-hand rule, and each step is seen from where the steps before it have led. An amount is fixed or a variable with a factor. The same list serves flat and spatial chains; `plane` makes it flat and refuses a step that leaves the plane, by its number. The distance from the base, or the position along a direction, is read at the end.

Turns make the result curved, so checking only the limits of each size can miss the worst case: a 100 mm link at 0 ±1° reaches farthest at 0°, between its limits. The reply therefore gives

- `worst_case`: guaranteed, no sizes within the limits go past it,
- `found`: the worst values that real sizes gave, with those sizes,
- `linear_estimate`: the straight-line estimate, which never decides a requirement.

`to_lower` and `to_upper` of a contribution, and `shift` of a cause, say how far the worst value comes back when that one size alone returns to nominal. In a sum that is its own part, as before. In a chain sizes act together, so these need not add up.

If a limit lies between `found` and `worst_case`, its status is `undecided` and the study is not satisfied. An unproven limit is never reported as met. Sums reply as before, apart from a new `unit` for each contribution.

Part of #36601

It also covers the open flat chains of #36600. Not included: closed loops and sliding contacts, an angle or the gap to a plane as the reading, positions after each step, part positions from the assembly, and simulation with real turns.

**Open questions of the concept, answered here as it recommends:** 2D and 3D share one kind of chain, and "undecided" is a possible result. The second is one status in `study/requirement.rs`.

**Limits:** at most 256 steps (a move counts once for each axis), 62 variables, two whole turns for an angle, and a fixed amount of work for each end of the range. A chain whose result is not known to a millionth of a millimetre is refused, never guessed: rounding adds up with every turn that is not a right angle, so with 45° at each joint 40 arms are answered and 48 are not. With many wide angles the guaranteed range stays loose: for a flat chain of 12 arms of 10 ±0.1 mm with ±1° at each joint, the guaranteed upper end was 44.9 mm and the largest value found 38.6 mm. 64 measures of the most expensive kind took about 16 s in an optimised build. The command counts as reading and runs on a copy (#40281), so it does not hold the window.

Changes a default: no

Test change: an angle used in a sum is still refused, but now where the sum uses it (`measure ..., row 1`) and no longer at the variable, because a variable may be an angle. In `study/tests.rs` the place of a size is written `Place::At(limit)`, because a size can now also lie between its limits; the expected values are the same.

## Validation

Commit 3756d9acff, on Linux:

- `cargo test -p solidcraft-engine --test integration -- tolerance_ schema`: 891 passed, 0 failed, 19 of them for `tolerance.study.evaluate`. Built with the `ci` profile, the engine crate itself without optimisation.
- `cargo test -p solidcraft-feature-tolerance --lib`: 16 passed.
- `cargo test -p cad-geom --lib _chain` in `solidcore/`: 40 passed, among them all of `limited_chain` and `placement_chain`.
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-feature-tolerance` and `cad-geom`: clean.
- `cargo fmt --check` for `solidcraft-engine`, `solidcraft-feature-tolerance` and `cad-geom`: clean.

| Case | Expected | Measured |
|---|---|---|
| 3 mm, then 4 mm at a relative 90° | (3, 4), distance 5 mm | equal within 1e-12 |
| Its effects | 0.6 and 0.8 mm/mm, -2.4 mm/rad | equal within 1e-12 |
| Arms 3 ±0.1 and 4 ±0.1 mm at 90 ±1° | 4.819256 to 5.183015 mm | 4.8192558 to 5.1830146 mm |
| Upper limits 5.2, 5.1833 and 5.18 mm on it | met, met, violated | met, met, violated |
| 100 mm link at 0 ±1° | x up to 100 mm at 0°, y ±1.745241 mm | equal within 1e-11, at 0° |
| 100 mm along x turned 1° about y | z = -1.745241 mm; 0 with the pivot at the measured point | equal within 1e-11 |
| Straight chain, 30 ±0.3 less 29.6 ±0.4 mm | as the sum: 0.4 mm, -0.3 to 1.1 mm | equal within 1e-12 |
| 12 arms of 10 mm at 0° -1°/+5°, along x | 120 mm, all straight at nominal | found and guaranteed, equal within 1e-11 |
| Offset of 0 to 0.1 mm turned by ±180°, lower limit -0.05 mm | violated at -0.1 mm, both sizes named | both named, shifts -0.2 and -0.1 mm |
| Ring of 24 fixed arms of 10 mm at 15°, upper limit 0 mm | closes: 0 mm, at the limit | `at_limit`, satisfied |
| 100 fixed arms at 45°, 26.131 mm away | refused, as rounding could decide | refused |
| 24 arms at 0 ±60°, a lower limit the search cannot settle | undecided, not satisfied | undecided, not satisfied |

## Screenshots of the behavior (when observable)

A command without a window. Request and complete reply for the two arms:

<details>
<summary>Request</summary>

```json
{
  "definition": {
    "variables": [
      {"id": "arm_1", "nominal": {"expression": "3 mm"},
       "limits": {"deviations": {"lower": "-0.1 mm", "upper": "0.1 mm"}}},
      {"id": "knee", "nominal": {"expression": "90 deg"},
       "limits": {"deviations": {"lower": "-1 deg", "upper": "1 deg"}}},
      {"id": "arm_2", "nominal": {"expression": "4 mm"},
       "limits": {"deviations": {"lower": "-0.1 mm", "upper": "0.1 mm"}}}
    ],
    "measures": [
      {"id": "reach",
       "equation": {"chain": {
         "plane": "xy",
         "steps": [
           {"move": {"x": {"variable": "arm_1"}}},
           {"turn": {"about": "z", "by": {"variable": "knee"}}},
           {"move": {"x": {"variable": "arm_2"}}}
         ],
         "read": "distance"}},
       "requirement": {"upper": "5.18 mm"}}
    ]
  }
}
```

</details>

<details>
<summary>Reply</summary>

```json
{
  "measures": [
    {
      "contributions": [
        {
          "factor": 0.6000000000000008,
          "name": "arm_1",
          "nominal": 3.0,
          "size_at_lower": 2.9,
          "size_at_upper": 3.1,
          "to_lower": -0.05943394085998399,
          "to_upper": 0.0605806698724356,
          "unit": "mm",
          "variable": "arm_1"
        },
        {
          "factor": -2.3999999999999986,
          "name": "knee",
          "nominal": 90.0,
          "size_at_lower": 91.0,
          "size_at_upper": 89.0,
          "to_lower": -0.040785341656513374,
          "to_upper": 0.04297567303167593,
          "unit": "deg",
          "variable": "knee"
        },
        {
          "factor": 0.7999999999999975,
          "name": "arm_2",
          "nominal": 4.0,
          "size_at_lower": 3.9,
          "size_at_upper": 4.1,
          "to_lower": -0.08024458967502213,
          "to_upper": 0.07979798210387212,
          "unit": "mm",
          "variable": "arm_2"
        }
      ],
      "found": {
        "lower": 4.819255810432626,
        "upper": 5.183014583390228
      },
      "id": "reach",
      "linear_estimate": {
        "constant": 3.76991118430775,
        "lower": 4.818112097952129,
        "upper": 5.1818879020478565
      },
      "margins": {
        "upper": -0.003014583390227976
      },
      "name": "reach",
      "nominal": 4.999999999999993,
      "required": {
        "upper": 5.18
      },
      "status": "violated",
      "violations": [
        {
          "actual": 5.183014583390228,
          "by": 0.003014583390227976,
          "causes": [
            {
              "at": "upper",
              "name": "arm_2",
              "shift": 0.07979798210387212,
              "size": 4.1,
              "variable": "arm_2"
            },
            {
              "at": "upper",
              "name": "arm_1",
              "shift": 0.0605806698724356,
              "size": 3.1,
              "variable": "arm_1"
            },
            {
              "at": "lower",
              "name": "knee",
              "shift": 0.04297567303167593,
              "size": 89.0,
              "variable": "knee"
            }
          ],
          "limit": "upper",
          "nominal_outside": false,
          "required": 5.18
        }
      ],
      "worst_case": {
        "lower": 4.819255810432591,
        "upper": 5.183014583390263
      }
    }
  ],
  "satisfied": false
}
```

</details>

## Integration status

Stacked on #40281, which adds `tolerance.study.evaluate`, and on the chain maths in #40178. `placement_chain.rs` gains only a factor for each link and two reasons to refuse. A trial merge of 3756d9acff with upstream `main` at 47d91ba1d8 had no conflicts.
