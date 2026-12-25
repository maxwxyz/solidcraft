> **Working note, not for the PR.** Validated so far: only the parts of 0210832810 named below, not the engine.
> Still running or to do for 0210832810: the engine tests of tolerance studies, `hostile_params_never_panic` and clippy.
> The example below is from the earlier head f18d9f7165 and its `evaluate` replies are shortened; a full one from the new head follows. Please wait for the engine tests of this head.
> `inspect` and `list` read on a copy (`READ_ON_A_COPY` in `control_job.rs`), not on the window, because `inspect` with a case builds another state of the design. The app crate's audit tests for that list have not been run here; they are left to CI.

## Validation

At 0210832810:

- `solidcraft-format`, filter `newer`: 14 passed (run on the working copy that was then committed).

At the earlier head f18d9f7165, before the text-id anchors and the new check of edits:

- `solidcraft-engine --test integration`, filter `tolerance_`: 56 passed.
- `solidcraft-doc`, filter `tolerance_study`: 7 passed. `solidcraft-feature-tolerance`: 6 passed.
- `hostile_params_never_panic`: passed.

### Example

The design has a parameter `span` of 30 mm. The replies to `evaluate` are shortened to the fields that matter here.

`tolerance.study.create`

```json
{
  "definition": {
    "measures": [
      {
        "equation": {
          "linear": [
            {
              "factor": 1,
              "variable": "housing"
            },
            {
              "factor": -1,
              "variable": "insert"
            }
          ]
        },
        "id": "gap",
        "name": "Assembly gap",
        "requirement": {
          "lower": "0 mm",
          "upper": "1 mm"
        }
      }
    ],
    "name": "Insert in housing",
    "variables": [
      {
        "id": "housing",
        "limits": {
          "deviations": {
            "lower": "-0.3 mm",
            "upper": "0.3 mm"
          }
        },
        "name": "Housing span",
        "nominal": {
          "expression": "span"
        }
      },
      {
        "id": "insert",
        "limits": {
          "deviations": {
            "lower": "-0.4 mm",
            "upper": "0.4 mm"
          }
        },
        "name": "Insert",
        "nominal": {
          "expression": "29.6 mm"
        }
      }
    ]
  }
}
```

replies

```json
{
  "measures": [
    "gap"
  ],
  "name": "Insert in housing",
  "study": 1,
  "variables": [
    "housing",
    "insert"
  ]
}
```

`tolerance.study.evaluate`

```json
{
  "study": "Insert in housing"
}
```

replies

```json
{
  "inputs": [
    {
      "lower": -0.3,
      "name": "Housing span",
      "nominal": 30.0,
      "upper": 0.3,
      "variable": "housing"
    },
    {
      "lower": -0.4,
      "name": "Insert",
      "nominal": 29.6,
      "upper": 0.4,
      "variable": "insert"
    }
  ],
  "margins": {
    "lower": -0.3000000000000014,
    "upper": -0.09999999999999853
  },
  "nominal": 0.3999999999999986,
  "satisfied": false,
  "status": "violated",
  "worst_case": {
    "lower": -0.3000000000000014,
    "upper": 1.0999999999999985
  }
}
```

The source changes, and the same request is sent again:

`parameters.change`

```json
{
  "expression": "30.4 mm",
  "name": "span"
}
```

replies

```json
{
  "name": "span",
  "value": 30.4
}
```

`tolerance.study.evaluate`

```json
{
  "study": "Insert in housing"
}
```

replies

```json
{
  "inputs": [
    {
      "lower": -0.3,
      "name": "Housing span",
      "nominal": 30.4,
      "upper": 0.3,
      "variable": "housing"
    },
    {
      "lower": -0.4,
      "name": "Insert",
      "nominal": 29.6,
      "upper": 0.4,
      "variable": "insert"
    }
  ],
  "margins": {
    "lower": 0.0999999999999972,
    "upper": -0.4999999999999971
  },
  "nominal": 0.7999999999999972,
  "satisfied": false,
  "status": "violated",
  "worst_case": {
    "lower": 0.0999999999999972,
    "upper": 1.4999999999999971
  }
}
```

