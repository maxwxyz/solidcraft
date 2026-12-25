Title: Tolerance studies: each size says how its production spreads, and the reply predicts the gap

## Change

`tolerance.study.evaluate` adds up the tolerances of single sizes, for example a housing and the insert that goes into it, and says how small or large the gap between them can get at worst. That worst case needs every part at its limit at the same time, which production rarely gives. Until now a study could not say how the parts really spread.

Now each size can have a `process`, kept apart from the limits of the drawing:

- `from_limits` (the default): today's assumption, centred between the limits, with the limits at 3 standard deviations. It can also be uniform or triangular.
- `normal`: known production, with a standard deviation or a capability Cp, and an offset of the mean.
- `bounded`: never outside its own two sizes, as with bought or sorted parts.
- `limits_only`: nothing but the limits is known. It counts in full, as in the worst case.

A study can have a `default_process`. The reply lists which process was used for each size, where it came from, and how many parts of a normal process fall outside the drawing's limits. They are stated and not cut off.

Each measure gets a `prediction`: mean, standard deviation, the range of three standard deviations, each size's share of the variance and the expected failures on both sides. For 30 ±0.3 less 29.6 ±0.4 mm that is 0.166667 mm, -0.1 to 0.9 mm, 36 % from the housing and 64 % from the insert, with 8,198 ppm below 0 and 159 ppm above 1 mm.

A process never changes the worst case, the margins, the violations or `satisfied`.

The formulas are in `solidcore/crates/cad-geom/src/spread_sum.rs`, the choices in `crates/feature-tolerance/src/study/process.rs` and `spread.rs`.

Decisions for review:

- Expected failures take the sum as normally distributed. That is exact when every size has a normal process. Otherwise `all_normal` is false: other shapes make the numbers an estimate, `limits_only` sizes an upper bound.
- With `limits_only` sizes, the failure rate of each side is the most there can be on its own. `outside_ppm` is the most there can be at one and the same mean, so it may be less than the two sides added up.
- Cp is refused when the two limits are the same, with the way out (`std_dev`). The study's default process does not apply to an `exact` size.
- Measured values, shared effects, drift and the planning factor are left for later pull requests, as in the concept.

Part of #36588

Changes a default: no

## Validation

On commit 2cca329883:

- `cad-geom`, `spread_sum`: 5 passed.
- `solidcraft-feature-tolerance`: 12 passed.
- Engine, `tolerance_study` (command and schema tests): 13 passed.

The engine tests were built without the geometry kernel (`--no-default-features`, `ci` profile). In that build, 8 of the 26 `tolerance_stack` tests fail with "this build has no geometry kernel", as they measure a real body; the other 18 pass. This change does not touch that command's code.

Expected and measured for 30 ±0.3 less 29.6 ±0.4 mm: √(0.1² + (0.4/3)²) = 0.166667, measured 0.16666666666666666; 0.4 ± 0.5 = -0.1 to 0.9; shares 0.01 / 0.027778 = 36 % and 64 %. ±0.3 mm at Cp 1 gives 0.1 mm. Uniform over [-1, 1] has variance 1/3, the triangle 1/6.

With a housing of σ 0.1 mm, an insert of 29.6 ±0.4 mm known only by its limits and 0 to 0.8 mm allowed, at most 500,000 ppm are below, at most 500,000 above, and at most 500,000 outside, not 1,000,000.

## Screenshots of the behavior (when observable)

None: a read-only command without a window. Its reply to the example, shortened, with a Cp of 1 given for the housing:

```json
{
  "satisfied": false,
  "measures": [
    {
      "id": "gap",
      "nominal": 0.3999999999999986,
      "worst_case": {
        "lower": -0.3000000000000014,
        "upper": 1.0999999999999985
      },
      "margins": {
        "lower": -0.3000000000000014,
        "upper": -0.09999999999999853
      },
      "status": "violated",
      "prediction": {
        "all_normal": true,
        "expected_outside": {
          "above_ppm": 159.10859015693754,
          "below_ppm": 8197.535924574724,
          "outside_ppm": 8356.64451473166
        },
        "limits_only": [],
        "mean": {
          "lower": 0.3999999999999986,
          "upper": 0.3999999999999986
        },
        "range": {
          "lower": -0.10000000000000142,
          "upper": 0.8999999999999986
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
      }
    }
  ],
  "processes": [
    {
      "distribution": "normal",
      "from_limits": false,
      "mean": 30.0,
      "name": "Housing span",
      "outside_limits": {
        "above_ppm": 1349.8980316288016,
        "below_ppm": 1349.8980316289574
      },
      "source": "variable",
      "std_dev": 0.09999999999999999,
      "variable": "housing"
    },
    {
      "distribution": "normal",
      "from_limits": true,
      "mean": 29.6,
      "name": "Insert",
      "outside_limits": {
        "above_ppm": 1349.8980316293134,
        "below_ppm": 1349.8980316293134
      },
      "source": "default",
      "std_dev": 0.13333333333333333,
      "variable": "insert"
    }
  ]
}
```

## Integration status

Stacked on #40281 (which includes #40280 and #40179), merged at cbb357cc2f. The simulation (#36593) builds on this pull request.
