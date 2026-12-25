# #40360, state of 8c02b272a8

**Still running (started 15:55 UTC):** the engine tests with the filter `tolerance_`, the CLI and engine Clippy at 8c02b272a8, one build after the other.

**Still to do:** the example below again from the CLI at 8c02b272a8, `hostile_params_never_panic` (see `offen.md`), the final text of this file.

**Code:** nothing planned.

## Validation

| Check | Commit | Result |
|---|---|---|
| `cargo test -p solidcraft-feature-tolerance --lib` | 8c02b272a8 | 38 passed |
| `cargo test -p cad-geom --lib` (in `solidcore/`) | 8c02b272a8 | 675 passed, 1 ignored |
| Clippy with `-D warnings`, all targets, for both crates | 8c02b272a8 | clean |
| `solidcraft-engine --test integration`, filter `tolerance_` | c2cc8ef653 | 60 passed |
| `solidcraft-engine --test integration`, filter `schema` | c2cc8ef653 | 848 passed |
| Clippy for `solidcraft-engine`, `--lib --test integration` | 287b76b43f | clean |

After c2cc8ef653 came comments and documentation (287b76b43f), then the rounding of a spread that is taken from two sizes, and the merge of the base (8c02b272a8).

| Case | Expected | Measured | From |
|---|---|---|---|
| A - B, 0.02 and 0.01 mm, independent | √0.0005 = 0.022361 mm | 0.022360679775 mm | command, c2cc8ef653 |
| A - B with the shared 0.01 mm (correlation 0.5) | √0.0003 = 0.017321 mm | 0.017320508076 mm | command, c2cc8ef653 |
| A + B, independent | 0.022361 mm | 0.022360679775 mm | command, c2cc8ef653 |
| A + B with the shared 0.01 mm | √0.0007 = 0.026458 mm | 0.026457513111 mm | command, c2cc8ef653 |
| Shares of A + B: A alone, B alone, clamping | 3/7, 0, 4/7 | 0.428571, 0, 0.571429 | command, c2cc8ef653 |
| Equal 0.02 mm, all of it shared, A - B and A + B | 0 and 0.04 mm | 0 and 0.04 mm | command, c2cc8ef653 |
| Worst case of A - B, with and without the effect | -0.09 to 0.09 mm | -0.09 to 0.09 mm | command, c2cc8ef653 |
| Simulated A - B and A + B, 10,000 attempts, seed 42 | 0.017321 and 0.026458 mm, standard error 0.7 % | 0.017302 and 0.026412 mm | command, c2cc8ef653 |
| 2 A + B - 1.5 C with factors 1.5, -2 and 0.5 | √0.008225 = 0.090692 mm | equal within 1e-14 | unit test, 8c02b272a8 |
| Sizes 29.7 to 30.3 mm that share all of 0.1 mm, A - B below 0 | 0 | 0, and 0 of 10,000 attempts | unit tests, 8c02b272a8 |

## Example: two seats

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

Complete reply (CLI built from c2cc8ef653):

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

Without `shared_effects`, `std_dev` is 0.022360679774997897 for both measures and the worst cases are the same.
