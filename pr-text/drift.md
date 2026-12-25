Title: Tolerance studies: a process mean may drift, and a planning factor widens the range without touching a failure rate

## Change

A tolerance study predicts how a gap varies from the spread of each size, with the mean of each process fixed. In a long run it is not: a tool wears and a machine is set up again. The prediction then promises fewer failures than there are.

A normal process can now say how far its mean may move:

- **`drift`** is a distance to each side, such as ±0.1 mm. Nobody knows how often the mean is where, so drifts add up in full, as in the worst case, and only the spreads add up statistically. Each failure rate is taken at the worst mean for it, and `outside_ppm` with the mean at one end at a time.
- **`shift_share`** is for a drift that is not known in mm. It gives the mean a share of half the limits' width, 0 to 1, and leaves the rest to the spread. It needs a process assumed from the limits.
- **`planning_factor`** (1 to 10) is a margin from experience. It adds a `planning` range beside the prediction, that many times 3 standard deviations beyond the mean. No failure rate reads it. `wider_than_worst_case` says when the worst case is the better number, which holds as long as the parts keep to their limits.
- **`effective_count`** shows how concentrated the variance is: 4 for four equal sources, 1 when a single one makes all of it.

The worst case and `satisfied` never read any of these. `tolerance.study.simulate` refuses a drifting mean, naming the row: drawing at its middle would hide the drift.

Decisions for review:

- A `drift` in mm leaves the spread as given, as in the [design concept](https://github.com/tangency-labs/solidcraft/issues/36588#issuecomment-8030804107). `shift_share` divides the limits between drift and spread, as #36609 asks.
- Only normal processes can drift.
- The factor widens the spread and not the drift, so that a drift is not counted twice.
- With a drift `all_normal` is false, because the failure rates are then an upper bound and not exact.

The formulas are in `cad_geom::process_drift` and `cad_geom::spread_sum`, the choices in `crates/feature-tolerance`.

Part of #36609

Changes a default: no

## Validation

All of this ran at c1d14ccc35.

| Check | Result |
|---|---|
| `cargo test -p solidcraft-feature-tolerance --lib` | 49 passed |
| `cargo test -p cad-geom --lib` in `solidcore/` | 679 passed, 1 ignored |
| `solidcraft-engine --test integration`, filter `tolerance_` | 63 passed |
| The same, `a_number_a_mode_ignores_is_not_bounded_in_the_schema` | passed |
| Clippy with `-D warnings`, all targets, for both small crates | clean |

Measured with the command line, 30 ±0.3 mm less 29.6 ±0.4 mm at 3σ, required from 0 to 1 mm:

| Case | Expected | Measured |
|---|---|---|
| No drift | 0.4 ±0.5 mm: -0.1 to 0.9 mm | -0.1 to 0.9 mm |
| Planning factor 1.5 | 0.75 mm: -0.35 to 1.15 mm | 0.75 mm, -0.35 to 1.15 mm |
| Failure rates with and without the factor | the same | 8197.54 and 159.11 in a million, both |
| `shift_share` 0, 0.5 and 1 on both parts | ±0.5, ±0.6 and ±0.7 mm | -0.1 to 0.9, -0.2 to 1.0 and -0.3 to 1.1 mm |
| `shift_share` 1 on the ±0.3 mm part only | ±0.7 mm | -0.3 to 1.1 mm |
| Drift of ±0.1 mm on the insert | -0.2 to 1.0 mm | -0.2 to 1.0 mm |
| The same, below 0, above 1 mm, either | 35930.32, 1349.90 and 35943.66 in a million | 35930.32, 1349.90 and 35943.66 |
| Effective count of shares of 36 % and 64 % | 1 / 0.5392 = 1.8546 | 1.8546 |
| Worst case in every row above | -0.3 to 1.1 mm | -0.3 to 1.1 mm |
| 0 -0.05/+0.6 mm with a `shift_share` of 1, parts outside their limits | 0 | 0 |

The unit tests also check twice the housing less 1.5 inserts with drifts of 0.1 and 0.2 mm: 0.5 mm of drift and a standard deviation of √0.08 = 0.282843 mm, equal within 1e-12.

Simulating the study with the drift is refused:

> row 2 `Insert`: nobody knows how often its mean is where in its drift, so no parts can be drawn: leave the drift out and give a `mean_offset` to try

<details><summary>Example: a drift of ±0.1 mm on the insert, request and complete reply</summary>

Request to `tolerance.study.evaluate`:

```json
{"definition": {"name": "Insert in housing",
 "variables": [
  {"id": "housing", "name": "Housing span", "nominal": {"expression": "30 mm"}, "limits": {"deviations": {"lower": "-0.3 mm", "upper": "0.3 mm"}}},
  {"id": "insert", "name": "Insert", "nominal": {"expression": "29.6 mm"}, "limits": {"deviations": {"lower": "-0.4 mm", "upper": "0.4 mm"}}, "process": {"from_limits": {"drift": "0.1 mm"}}}],
 "planning_factor": 1.5,
 "measures": [{"id": "gap", "name": "Assembly gap", "equation": {"linear": [{"variable": "housing", "factor": 1}, {"variable": "insert", "factor": -1}]}, "requirement": {"lower": "0 mm", "upper": "1 mm"}}]}}
```

Reply:

```json
{
  "measures": [
    {
      "contributions": [
        {
          "factor": 1.0,
          "name": "Housing span",
          "nominal": 30.0,
          "size_at_lower": 29.7,
          "size_at_upper": 30.3,
          "to_lower": -0.3,
          "to_upper": 0.3,
          "variable": "housing"
        },
        {
          "factor": -1.0,
          "name": "Insert",
          "nominal": 29.6,
          "size_at_lower": 30.0,
          "size_at_upper": 29.200000000000003,
          "to_lower": -0.4,
          "to_upper": 0.4,
          "variable": "insert"
        }
      ],
      "id": "gap",
      "margins": {
        "lower": -0.3000000000000014,
        "upper": -0.09999999999999853
      },
      "name": "Assembly gap",
      "nominal": 0.3999999999999986,
      "planning": {
        "allowance": 0.75,
        "factor": 1.5,
        "range": {
          "lower": -0.4500000000000014,
          "upper": 1.2499999999999987
        },
        "wider_than_worst_case": true
      },
      "prediction": {
        "all_normal": false,
        "drift": 0.1,
        "effective_count": 1.8545994065281894,
        "expected_outside": {
          "above_ppm": 1349.8980316257732,
          "below_ppm": 35930.319112850346,
          "outside_ppm": 35943.66486186619
        },
        "limits_only": [],
        "mean": {
          "lower": 0.2999999999999986,
          "upper": 0.49999999999999856
        },
        "range": {
          "lower": -0.20000000000000143,
          "upper": 0.9999999999999986
        },
        "std_dev": 0.16666666666666666,
        "std_devs": 3.0,
        "variance_shares": [
          {
            "name": "Housing span",
            "share": 0.36,
            "variable": "housing"
          },
          {
            "name": "Insert",
            "share": 0.6400000000000001,
            "variable": "insert"
          }
        ]
      },
      "required": {
        "lower": 0.0,
        "upper": 1.0
      },
      "status": "violated",
      "violations": [
        {
          "actual": -0.3000000000000014,
          "by": 0.3000000000000014,
          "causes": [
            {
              "at": "upper",
              "name": "Insert",
              "shift": -0.4,
              "size": 30.0,
              "variable": "insert"
            },
            {
              "at": "lower",
              "name": "Housing span",
              "shift": -0.3,
              "size": 29.7,
              "variable": "housing"
            }
          ],
          "limit": "lower",
          "nominal_outside": false,
          "required": 0.0
        },
        {
          "actual": 1.0999999999999985,
          "by": 0.09999999999999853,
          "causes": [
            {
              "at": "lower",
              "name": "Insert",
              "shift": 0.4,
              "size": 29.200000000000003,
              "variable": "insert"
            },
            {
              "at": "upper",
              "name": "Housing span",
              "shift": 0.3,
              "size": 30.3,
              "variable": "housing"
            }
          ],
          "limit": "upper",
          "nominal_outside": false,
          "required": 1.0
        }
      ],
      "worst_case": {
        "lower": -0.3000000000000014,
        "upper": 1.0999999999999985
      }
    }
  ],
  "name": "Insert in housing",
  "processes": [
    {
      "distribution": "normal",
      "from_limits": true,
      "mean": 30.0,
      "name": "Housing span",
      "outside_limits": {
        "above_ppm": 1349.8980316283282,
        "below_ppm": 1349.8980316283282
      },
      "source": "default",
      "std_dev": 0.09999999999999999,
      "variable": "housing"
    },
    {
      "distribution": "normal",
      "drift": 0.1,
      "from_limits": true,
      "mean": 29.6,
      "name": "Insert",
      "outside_limits": {
        "above_ppm": 12224.472655036074,
        "below_ppm": 12224.472655036074
      },
      "source": "variable",
      "std_dev": 0.13333333333333333,
      "variable": "insert"
    }
  ],
  "satisfied": false
}
```

</details>

## Screenshots of the behavior (when observable)

Two commands take more fields; no window changes. The request and the reply above show the behaviour.

## Integration status

Builds on #40360 at 8c02b272a8, which is merged in. Together with upstream `main` at 47d91ba1d8 it merges without conflicts.
