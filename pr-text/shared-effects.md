Title: Tolerance studies: parts made in one setup can share a named cause, which cancels in a gap and adds up in a sum

## Change

A tolerance study says how production spreads each size and predicts the gap that results. Until now it took all sizes as independent. Two seats machined in one clamping are not: they tend to be off to the same side. That cancels in the distance between them and adds up in their sum, so the prediction was too wide for one and too narrow for the other.

A study can now name such a cause under `shared_effects`: its standard deviation, and the variables it moves with a factor each. `tolerance.study.evaluate` takes it into the prediction, and `tolerance.study.simulate` draws it once an attempt.

- The effect is part of the spread given for each variable and not added to it, because a measured spread already contains it. This is the recommended answer to the first question in the [design concept](https://github.com/tangency-labs/solidcraft/issues/36588#issuecomment-8030804107), which the maintainers have not answered yet. It is decided in one function, `Shared::of`.
- In `variance_shares` the effect has a row of its own. All rows are 0 or more and add up to 1, or are all 0 when nothing varies.
- An effect larger than the spread of one of its variables is refused, also when only several effects together are. The message names the effect, the row and what to change.
- The worst case, the margins and `satisfied` never read an effect.
- Each variable it moves needs a normal process, known or assumed from its limits. A table of correlations is left for later, as the concept suggests.

The formulas are in `cad_geom::shared_spread`, the choices in `crates/feature-tolerance`. Without `shared_effects`, a study gives the same reply as before.

Part of #36592

Changes a default: no

## Validation

All of this ran at 8c02b272a8.

| Check | Result |
|---|---|
| `cargo test -p solidcraft-feature-tolerance --lib` | 38 passed |
| `cargo test -p cad-geom --lib` in `solidcore/` | 675 passed, 1 ignored |
| `solidcraft-engine --test integration`, filter `tolerance_` | 60 passed |
| The same, filter `schema` | 845 passed, and 3 clearance tests refused for lack of memory: a build beside them had filled the container's file cache, which `inspect.clearance` counts as used. With the cache released, the same binary passes all 6 clearance tests. |
| Clippy with `-D warnings`: both crates with all targets, `solidcraft-engine` with `--lib --test integration` | clean |

Measured with the command line, seats of 0.02 mm and 0.01 mm standard deviation:

| Case | Expected | Measured |
|---|---|---|
| A - B, independent | √0.0005 = 0.022361 mm | 0.022360680 mm |
| A - B, sharing 0.01 mm (a correlation of 0.5) | √0.0003 = 0.017321 mm | 0.017320508 mm |
| A + B, independent | √0.0005 = 0.022361 mm | 0.022360680 mm |
| A + B, sharing 0.01 mm | √0.0007 = 0.026458 mm | 0.026457513 mm |
| Shares of A + B: A alone, B alone, the clamping | 3/7, 0, 4/7 | 0.428571, 0, 0.571429 |
| Two seats of 0.02 mm that share all of it, A - B and A + B | 0 and 0.04 mm | 0 and 0.04 mm |
| Worst case of A - B, with and without the effect | -0.09 to 0.09 mm | -0.09 to 0.09 mm, both |
| 2 A + B - 1.5 C of 0.05, 0.04 and 0.03 mm, sharing 0.02 mm by 1.5, -2 and 0.5 | √0.008225 = 0.090692 mm | 0.090691786 mm |
| The same, simulated 10,000 times, seed 42 | 0.090692 mm, standard error 0.7 % | 0.089990 mm (0.8 % less) |
| A - B and A + B with the clamping, simulated 10,000 times, seed 42 | 0.017321 and 0.026458 mm, standard error 0.7 % | 0.017302 and 0.026412 mm |
| Two sizes of 29.7 to 30.3 mm that share all of their 0.1 mm, A - B below 0 | 0 in a million, 0 of 10,000 attempts | 0 and 0 |

An effect of 0.011 mm on the same seats is refused:

> shared effect `Same clamping`: row 2: the shared part of `Seat B` is larger than its whole spread, which includes it: give the effect a smaller `std_dev` or `factor`

<details><summary>Example: the request with both seats and its complete reply</summary>

Request to `tolerance.study.evaluate`:

```json
{"definition": {"name": "Two seats in one clamping",
 "variables": [
  {"id": "seat_a", "name": "Seat A", "nominal": {"expression": "20 mm"}, "limits": {"deviations": {"lower": "-0.06 mm", "upper": "0.06 mm"}}, "process": {"normal": {"std_dev": "0.02 mm"}}},
  {"id": "seat_b", "name": "Seat B", "nominal": {"expression": "20 mm"}, "limits": {"deviations": {"lower": "-0.03 mm", "upper": "0.03 mm"}}, "process": {"normal": {"std_dev": "0.01 mm"}}}],
 "shared_effects": [{"name": "Same clamping", "std_dev": "0.01 mm", "acts_on": [{"variable": "seat_a", "factor": 1}, {"variable": "seat_b", "factor": 1}]}],
 "measures": [
  {"id": "difference", "name": "A - B", "equation": {"linear": [{"variable": "seat_a", "factor": 1}, {"variable": "seat_b", "factor": -1}]}, "requirement": {"lower": "-0.05 mm", "upper": "0.05 mm"}},
  {"id": "sum", "name": "A + B", "equation": {"linear": [{"variable": "seat_a", "factor": 1}, {"variable": "seat_b", "factor": 1}]}}]}}
```

Reply:

```json
{
  "measures": [
    {
      "contributions": [
        {
          "factor": 1.0,
          "name": "Seat A",
          "nominal": 20.0,
          "size_at_lower": 19.94,
          "size_at_upper": 20.06,
          "to_lower": -0.06,
          "to_upper": 0.06,
          "variable": "seat_a"
        },
        {
          "factor": -1.0,
          "name": "Seat B",
          "nominal": 20.0,
          "size_at_lower": 20.03,
          "size_at_upper": 19.97,
          "to_lower": -0.03,
          "to_upper": 0.03,
          "variable": "seat_b"
        }
      ],
      "id": "difference",
      "margins": {
        "lower": -0.039999999999999994,
        "upper": -0.039999999999999994
      },
      "name": "A - B",
      "nominal": 0.0,
      "prediction": {
        "all_normal": true,
        "expected_outside": {
          "above_ppm": 1946.2085613511601,
          "below_ppm": 1946.2085613511601,
          "outside_ppm": 3892.4171227023203
        },
        "limits_only": [],
        "mean": {
          "lower": 0.0,
          "upper": 0.0
        },
        "range": {
          "lower": -0.05196152422706632,
          "upper": 0.05196152422706632
        },
        "std_dev": 0.017320508075688773,
        "std_devs": 3.0,
        "variance_shares": [
          {
            "name": "Seat A",
            "share": 1.0,
            "variable": "seat_a"
          },
          {
            "name": "Seat B",
            "share": 0.0,
            "variable": "seat_b"
          },
          {
            "share": 0.0,
            "shared_effect": "Same clamping"
          }
        ]
      },
      "required": {
        "lower": -0.05,
        "upper": 0.05
      },
      "status": "violated",
      "violations": [
        {
          "actual": -0.09,
          "by": 0.039999999999999994,
          "causes": [
            {
              "at": "lower",
              "name": "Seat A",
              "shift": -0.06,
              "size": 19.94,
              "variable": "seat_a"
            },
            {
              "at": "upper",
              "name": "Seat B",
              "shift": -0.03,
              "size": 20.03,
              "variable": "seat_b"
            }
          ],
          "limit": "lower",
          "nominal_outside": false,
          "required": -0.05
        },
        {
          "actual": 0.09,
          "by": 0.039999999999999994,
          "causes": [
            {
              "at": "upper",
              "name": "Seat A",
              "shift": 0.06,
              "size": 20.06,
              "variable": "seat_a"
            },
            {
              "at": "lower",
              "name": "Seat B",
              "shift": 0.03,
              "size": 19.97,
              "variable": "seat_b"
            }
          ],
          "limit": "upper",
          "nominal_outside": false,
          "required": 0.05
        }
      ],
      "worst_case": {
        "lower": -0.09,
        "upper": 0.09
      }
    },
    {
      "contributions": [
        {
          "factor": 1.0,
          "name": "Seat A",
          "nominal": 20.0,
          "size_at_lower": 19.94,
          "size_at_upper": 20.06,
          "to_lower": -0.06,
          "to_upper": 0.06,
          "variable": "seat_a"
        },
        {
          "factor": 1.0,
          "name": "Seat B",
          "nominal": 20.0,
          "size_at_lower": 19.97,
          "size_at_upper": 20.03,
          "to_lower": -0.03,
          "to_upper": 0.03,
          "variable": "seat_b"
        }
      ],
      "id": "sum",
      "margins": {},
      "name": "A + B",
      "nominal": 40.0,
      "prediction": {
        "all_normal": true,
        "limits_only": [],
        "mean": {
          "lower": 40.0,
          "upper": 40.0
        },
        "range": {
          "lower": 39.920627460668065,
          "upper": 40.079372539331935
        },
        "std_dev": 0.026457513110645908,
        "std_devs": 3.0,
        "variance_shares": [
          {
            "name": "Seat A",
            "share": 0.4285714285714285,
            "variable": "seat_a"
          },
          {
            "name": "Seat B",
            "share": 0.0,
            "variable": "seat_b"
          },
          {
            "share": 0.5714285714285713,
            "shared_effect": "Same clamping"
          }
        ]
      },
      "required": {},
      "status": "open",
      "violations": [],
      "worst_case": {
        "lower": 39.91,
        "upper": 40.09
      }
    }
  ],
  "name": "Two seats in one clamping",
  "processes": [
    {
      "distribution": "normal",
      "from_limits": false,
      "mean": 20.0,
      "name": "Seat A",
      "outside_limits": {
        "above_ppm": 1349.898031626441,
        "below_ppm": 1349.898031626441
      },
      "source": "variable",
      "std_dev": 0.02,
      "variable": "seat_a"
    },
    {
      "distribution": "normal",
      "from_limits": false,
      "mean": 20.0,
      "name": "Seat B",
      "outside_limits": {
        "above_ppm": 1349.8980316217178,
        "below_ppm": 1349.8980316217178
      },
      "source": "variable",
      "std_dev": 0.01,
      "variable": "seat_b"
    }
  ],
  "satisfied": false
}
```

</details>

## Screenshots of the behavior (when observable)

Two commands take one more field; no window changes. The request and the reply above show the behaviour.

## Integration status

Builds on #40296 at 08747091ab, which is merged in. Together with upstream `main` at 47d91ba1d8 it merges without conflicts.
