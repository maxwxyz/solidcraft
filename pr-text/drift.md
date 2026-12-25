# #40361, state of c1d14ccc35

**Still running:** #40360's builds first. The same run then does the unit tests, the engine tests with the filter `tolerance_`, the CLI and Clippy at c1d14ccc35.

**Still to do:** the example below again from the CLI at c1d14ccc35, `hostile_params_never_panic` (see `offen.md`), the final text of this file.

**Code:** nothing planned.

## Validation

| Check | Commit | Result |
|---|---|---|
| `cargo test -p solidcraft-feature-tolerance --lib` | c1d14ccc35 | 49 passed |
| Clippy with `-D warnings`, all targets, for that crate | c1d14ccc35 | clean |
| `cargo test -p cad-geom --lib -- spread process_drift` (in `solidcore/`) | 8a6a3f707a | 21 passed |
| Clippy for `cad-geom`, all targets | 8a6a3f707a | clean |
| `solidcraft-engine --test integration`, filter `tolerance` | d9304a3250 | 66 passed |
| `solidcraft-engine --test integration`, filter `schema` | d9304a3250 | 845 passed |
| Clippy for `solidcraft-engine`, `--lib --test integration` | d9304a3250 | clean |

The engine has not been tested on this branch since d9304a3250. New since then: `outside_ppm` counts the mean at one end at a time, `all_normal` is false with drift, a part exactly on its limit is not counted outside, and the base was merged several times.

| Case | Expected | Measured | From |
|---|---|---|---|
| 0.3 and 0.4 mm at 3σ, no drift | ±0.5 mm | ±0.5 mm | unit test, c1d14ccc35 |
| Planning factor 1.5 | 0.75 mm, -0.35 to 1.15 mm, failure rates unchanged | equal within 1e-12, the rest of the result identical | unit test, c1d14ccc35 |
| `shift_share` 0, 0.5 and 1 | ±0.5, ±0.6 and ±0.7 mm | equal within 1e-12 | unit test, c1d14ccc35 |
| Drift of ±0.1 mm on the insert | -0.2 to 1.0 mm | equal within 1e-12 | unit test, c1d14ccc35 |
| The same, below 0, above 1 mm, either | 3.59303 %, 0.13499 %, 3.59437 % | equal within 1e-9 | unit test, c1d14ccc35 |
| Drifts of 0.1 and 0.2 mm with factors 2 and -1.5 | 0.5 mm, σ 0.282843 mm | equal within 1e-12 | unit test, c1d14ccc35 |

## Example: a drift of ±0.1 mm on the insert

Request to `tolerance.study.evaluate`:

```json
{"definition": {"name": "Insert in housing",
 "variables": [
  {"id": "housing", "name": "Housing span", "nominal": {"expression": "30 mm"}, "limits": {"deviations": {"lower": "-0.3 mm", "upper": "0.3 mm"}}},
  {"id": "insert", "name": "Insert", "nominal": {"expression": "29.6 mm"}, "limits": {"deviations": {"lower": "-0.4 mm", "upper": "0.4 mm"}}, "process": {"from_limits": {"drift": "0.1 mm"}}}],
 "planning_factor": 1.5,
 "measures": [{"id": "gap", "name": "Assembly gap", "equation": {"linear": [{"variable": "housing", "factor": 1}, {"variable": "insert", "factor": -1}]}, "requirement": {"lower": "0 mm", "upper": "1 mm"}}]}}
```

Complete reply (CLI built from d9304a3250). **Two values are out of date:** at c1d14ccc35 `all_normal` is `false` and `outside_ppm` is 35943.66, as the unit test checks. Please don't use this reply in the PR; the new one follows.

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
        "all_normal": true,
        "drift": 0.1,
        "effective_count": 1.8545994065281894,
        "expected_outside": {
          "above_ppm": 1349.8980316257732,
          "below_ppm": 35930.319112850346,
          "outside_ppm": 37280.21714447612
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
        "above_ppm": 1349.8980316288016,
        "below_ppm": 1349.8980316289574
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
        "above_ppm": 12224.472655039452,
        "below_ppm": 12224.472655039452
      },
      "source": "variable",
      "std_dev": 0.13333333333333333,
      "variable": "insert"
    }
  ],
  "satisfied": false
}
```
