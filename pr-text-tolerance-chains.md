<!-- Branch: claude/tolerance-spatial-chains, commit 3393fb7cc93b632858848f8bb8fce77abd0e668c.
Stacked on claude/tolerance-study-evaluate (37cce88708) and claude/tolerance-chain-maths (1ddad36fb4).
Upstream main has fdf1554862 or later; not merged here. -->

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

If a limit lies between `found` and `worst_case`, its status is `undecided` and the study is not satisfied. An unproven limit is never reported as met. Sums reply as before, apart from a new `unit` for each contribution.

Part of #36601

It also covers the open flat chains of #36600. Not included: closed loops and sliding contacts, an angle or the gap to a plane as the reading, positions after each step, part positions from the assembly, and simulation with real turns.

**Open questions of the concept, answered here as it recommends:** 2D and 3D share one kind of chain, and "undecided" is a possible result. The second is one status in `study/requirement.rs`.

**Limits:** at most 256 steps (a move counts once for each axis), 62 variables, two whole turns for an angle, and a fixed amount of work for each end of the range. With many wide angles the guaranteed range stays loose. In a measured flat chain of 12 arms with ±1° at each joint it was still about 8 mm wider than what was found, on a reach of some 35 mm. 64 measures of the most expensive kind took about 17 s in an optimised build.

Changes a default: no

Test change: an angle used in a sum is still refused, but now where the sum uses it (`measure ..., row 1`) and no longer at the variable, because a variable may be an angle. In `study/tests.rs` the place of a size is written `Place::At(limit)`, because a size can now also lie between its limits; the expected values are the same.

## Validation

Commit 3393fb7cc9, on Linux:

- `cargo test -p solidcraft-engine --test integration -- tolerance_`: 54 passed, 0 failed, 17 of them for `tolerance.study.evaluate`. Built with the `ci` profile, the engine crate itself without optimisation, to fit into 15 GB of memory.
- `cargo test -p solidcraft-feature-tolerance --lib`: 12 passed.
- `cargo test -p cad-geom --lib` in `solidcore/`: 658 passed, 1 ignored.
- Clippy with `-D warnings`: clean for `solidcraft-engine` (library and `integration`) and `solidcraft-feature-tolerance`. In `cad-geom` it reports two uses of `powi` in the tests of `scatter.rs`, which this change does not touch.
- `cargo fmt --check` for the three crates; `cargo xtask layers`, `app-geometry`, `lists` and `mesh-decisions`: passed.

Not run: the full `cargo xtask ci`, the wasm build, and the engine's library tests, among them `hostile_params_never_panic`; that test binary did not fit into the memory of the machine.

| Case | Expected | Measured |
|---|---|---|
| 3 mm, then 4 mm at a relative 90° | (3, 4), distance 5 mm | equal within 1e-12 |
| Its effects | 0.6 and 0.8 mm/mm, -2.4 mm/rad | equal within 1e-12 |
| Arms 3 ±0.1 and 4 ±0.1 mm at 90 ±1° | 4.819256 to 5.183015 mm | 4.8192558 to 5.1830146 mm |
| Upper limits 5.2, 5.1833 and 5.18 mm on it | met, met, violated | met, met, violated |
| 100 mm link at 0 ±1° | x up to 100 mm at 0°, y ±1.745241 mm | equal within 1e-11, at 0° |
| 100 mm along x turned 1° about y | z = -1.745241 mm; 0 with the pivot at the measured point | equal within 1e-11 |
| Straight chain, 30 ±0.3 less 29.6 ±0.4 mm | as the sum: 0.4 mm, -0.3 to 1.1 mm | equal within 1e-12 |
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
          "to_lower": -0.05935226918574976,
          "to_upper": 0.060632371551998965,
          "unit": "mm",
          "variable": "arm_1"
        },
        {
          "factor": -2.3999999999999986,
          "name": "knee",
          "nominal": 90.0,
          "size_at_lower": 91.0,
          "size_at_upper": 89.0,
          "to_lower": -0.04206270254400568,
          "to_upper": 0.04171178812265097,
          "unit": "deg",
          "variable": "knee"
        },
        {
          "factor": 0.7999999999999975,
          "name": "arm_2",
          "nominal": 4.0,
          "size_at_lower": 3.9,
          "size_at_upper": 4.1,
          "to_lower": -0.07963415994298195,
          "to_upper": 0.08035431835221463,
          "unit": "mm",
          "variable": "arm_2"
        }
      ],
      "found": {
        "lower": 4.81925581043266,
        "upper": 5.183014583390192
      },
      "id": "reach",
      "linear_estimate": {
        "constant": 3.76991118430775,
        "lower": 4.818112097952129,
        "upper": 5.1818879020478565
      },
      "margins": {
        "upper": -0.003014583390192449
      },
      "name": "reach",
      "nominal": 4.999999999999993,
      "required": {
        "upper": 5.18
      },
      "status": "violated",
      "violations": [
        {
          "actual": 5.183014583390192,
          "by": 0.003014583390192449,
          "causes": [
            {
              "at": "upper",
              "name": "arm_2",
              "shift": 0.08035431835221463,
              "size": 4.1,
              "variable": "arm_2"
            },
            {
              "at": "upper",
              "name": "arm_1",
              "shift": 0.060632371551998965,
              "size": 3.1,
              "variable": "arm_1"
            },
            {
              "at": "lower",
              "name": "knee",
              "shift": 0.04171178812265097,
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

Stacked on the pull request that adds `tolerance.study.evaluate` and on the one with the chain maths (#40178). `placement_chain.rs` gains only a factor for each link. No upstream `main` was merged into this branch; a trial merge with 29ae86b186 had no conflicts.
