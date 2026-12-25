# PR text for `claude/tolerance-temperature`

**Title:** Tolerance studies: check a gap at operating temperature, with an expansion value for each size

**Body:**

## Change

A bore and a shaft that fit on the bench may not fit when they are warm, because different materials grow by different amounts. This adds a read-only command, `tolerance.study.temperature`, for people who check fits and gaps, and for the scripts and agents that do it for them. It takes the study that `tolerance.study.evaluate` takes and answers whether each gap still keeps its limits at the temperatures you give.

A 100 mm bore (12 µm/(m·K)) and a 99.95 mm shaft (23 µm/(m·K)), both measured at 20 °C, have a gap of 0.05 mm. At 70 °C they measure 100.06 and 100.0649425 mm, so they overlap by 0.0049425 mm. The reply says so, and that the gap reaches 0 at about 65.50 °C.

- **Expansion** is typed in for each size: `{"per_k": 0.000012, "note": "supplier sheet"}`, or `"none"` for a size that does not grow. A missing value stops a case that differs from the reference temperature and names the row; it is never taken as zero.
- **Temperatures** are a number with °C, °F or K, fixed or a range. The sizes hold at 20 °C unless the study says otherwise.
- **One shared range** warms everything together, so it never pairs a hot shaft with a cold bore. Single sizes can have another temperature or a range of their own. For 20 to 70 °C the example gives -0.0049 to 0.05 mm with one shared range, and -0.0649 to 0.11 mm with a range for each part.
- **Limits grow with their size.** A fixed length in the equation does not.
- **The result is a proof, not a table of samples.** The gap is a straight line in every size and temperature, so the ends of the ranges cover everything between. The reply marks it `proven`. The maths is in `cad-geom`, on plain numbers.

Nothing is saved in the design, and there is no window for it. Like `tolerance.study.evaluate`, the command counts as reading and runs on a copy, so it does not hold the window. Not part of this: expansion from a part's material, saved cases, 2D and 3D chains, heat flow, clamping and stress.

This follows the recommended answers to the two open questions in the issue, which the maintainers have not answered yet: temperatures are a field of their own instead of a unit in all expressions, and a missing expansion value stops the case. The second is one check in `study/temperature.rs`. The command is separate from `tolerance.study.evaluate`; both read the same definition.

Part of #36599. Builds on the pull request that adds `tolerance.study.evaluate` (#36586) and needs it first.

Changes a default: no

## Validation

At commit 57a3236032, on Linux:

- `cad-geom`, `thermal_range`, `linear_range` and `tolerance_stack`: 13 passed. One test compares 300 random sums with every corner of temperatures and tolerances, and with points between.
- `solidcraft-feature-tolerance`: 14 passed.
- Engine, `tolerance_study`: 18 passed, 8 of them for the new command. `tolerance_stack`: 26 passed. `control_pending`: 6 passed.
- Engine, every test with `schema` in its name: 1274 passed, `a_number_a_mode_ignores_is_not_bounded_in_the_schema` among them. `hostile_params_never_panic` passed.
- `solidcraft-ui-egui`: `copy_read_audit` 2 passed, `control_job` 31 passed (2 ignored), `i18n` 158 passed.
- Clippy with `-D warnings` for `cad-geom` (library), `solidcraft-feature-tolerance` and `solidcraft-engine` (library and integration tests); formatting of the changed Rust files.
- `cargo xtask lists`, `layers`, `app-geometry`, `skills` and `mesh-decisions`.

The engine and `ui-egui` tests were built with `solidcore-kernel` unoptimised, to fit the machine's memory.

| Bore and shaft | Expected gap | Measured |
|---|---|---|
| both at 20 °C | 0.05 mm | 0.05 mm |
| both at 70 °C | -0.0049425 mm | -0.0049425 mm |
| gap reaches 0 | 20 + 0.05 / 0.00109885 = 65.502 °C | 65.502 °C |
| only the bore at 70 °C | 0.11 mm | 0.11 mm |
| both 20 to 70 °C, one range | -0.0049425 to 0.05 mm | the same |
| 20 to 70 °C, a range for each | -0.0649425 to 0.11 mm | the same |

## Screenshots of the behavior (when observable)

None: a read-only command without a window. Its output for the example is in Validation.

## Integration status

Stacked on `claude/tolerance-study-evaluate` at 98dec159a8. Update the upstream commit and the status of open pull requests before opening.

---

# Not part of the PR text: output of the command

`solidcraft-cli run example.json --results --quiet --param-check strict`, built from 57a3236032.

`example.json`:

```json
[
  {
    "command": "tolerance.study.temperature",
    "params": {
      "definition": {
        "variables": [
          {
            "id": "bore",
            "nominal": {
              "expression": "100 mm"
            },
            "limits": "exact",
            "expansion": {
              "per_k": 1.2e-05
            }
          },
          {
            "id": "shaft",
            "nominal": {
              "expression": "99.95 mm"
            },
            "limits": "exact",
            "expansion": {
              "per_k": 2.3e-05,
              "note": "supplier sheet"
            }
          }
        ],
        "measures": [
          {
            "id": "gap",
            "equation": {
              "linear": [
                {
                  "variable": "bore",
                  "factor": 1
                },
                {
                  "variable": "shaft",
                  "factor": -1
                }
              ]
            },
            "requirement": {
              "lower": "0 mm"
            }
          }
        ]
      },
      "case": {
        "temperature": {
          "value": 70,
          "unit": "C"
        }
      }
    }
  }
]
```

Output:

```json
[
  {
    "measures": [
      {
        "bound": "proven",
        "crossings": [
          {
            "limit": "lower",
            "required": 0.0,
            "temperature": 65.50211584837537,
            "value": "worst_case",
            "violated": "above"
          },
          {
            "limit": "lower",
            "required": 0.0,
            "temperature": 65.50211584837537,
            "value": "nominal",
            "violated": "above"
          }
        ],
        "id": "gap",
        "lower": {
          "growth": [
            {
              "name": "bore",
              "shift": 0.05999999999998806,
              "variable": "bore"
            },
            {
              "name": "shaft",
              "shift": -0.11494249999999795,
              "variable": "shaft"
            }
          ],
          "nominal": -0.004942500000012728,
          "temperatures": [
            {
              "temperature": 70.0
            }
          ],
          "value": -0.004942500000012728
        },
        "margins": {
          "lower": -0.004942500000012728
        },
        "name": "gap",
        "reference": {
          "nominal": 0.04999999999999716,
          "worst_case": {
            "lower": 0.04999999999999716,
            "upper": 0.04999999999999716
          }
        },
        "required": {
          "lower": 0.0
        },
        "status": "violated",
        "upper": {
          "growth": [
            {
              "name": "bore",
              "shift": 0.05999999999998806,
              "variable": "bore"
            },
            {
              "name": "shaft",
              "shift": -0.11494249999999795,
              "variable": "shaft"
            }
          ],
          "nominal": -0.004942500000012728,
          "temperatures": [
            {
              "temperature": 70.0
            }
          ],
          "value": -0.004942500000012728
        },
        "violations": [
          {
            "actual": -0.004942500000012728,
            "by": 0.004942500000012728,
            "causes": [],
            "limit": "lower",
            "nominal_outside": true,
            "required": 0.0
          }
        ]
      }
    ],
    "reference_temperature": 20.0,
    "satisfied": false,
    "variables": [
      {
        "expansion": {
          "per_k": 0.000012
        },
        "id": "bore",
        "max_temperature": 70.0,
        "min_temperature": 70.0,
        "name": "bore",
        "nominal_at_max_temperature": 100.05999999999999,
        "nominal_at_min_temperature": 100.05999999999999
      },
      {
        "expansion": {
          "note": "supplier sheet",
          "per_k": 0.000023
        },
        "id": "shaft",
        "max_temperature": 70.0,
        "min_temperature": 70.0,
        "name": "shaft",
        "nominal_at_max_temperature": 100.0649425,
        "nominal_at_min_temperature": 100.0649425
      }
    ]
  }
]
```
