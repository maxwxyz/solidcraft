> **Working note, not for the PR.** Complete: nothing is running or left to do for 0210832810. The rest of this file is the full PR text; the example ran on this commit.
> `inspect` and `list` read on a copy (`READ_ON_A_COPY` in `control_job.rs`), not on the window, because `inspect` with a case builds another state of the design. The app crate's audit tests for that list have not been run here; they are left to CI.
> The 671 `cad-geom` tests on macOS ran in another session, so they are not in the text.

# Tolerance studies: a study is saved with the design and follows its parameters and drawing dimensions

## Change

A tolerance study says which sizes of an assembly vary, what gap they leave, and what that gap must keep to. `tolerance.study.evaluate` could only check a study written out in full in every request. Now a study can be saved with the design, opened again next week, and checked with one line: `{"study": "Insert in housing"}`.

- **Commands:** `tolerance.study.create`, `edit`, `list`, `inspect` and `remove`. Each edit is one undo step and rebuilds nothing. An edit is a list of changes, made all or not at all. `create` can also copy a study.
- **Live sizes:** a size can be a value, a design parameter, a formula or a drawing dimension. The design saves where a size comes from, never what it came to, so a study cannot pass on an old value.
- **Lost sources:** when a drawing dimension or its geometry is deleted, the study stays. `inspect` shows the row as `lost`, and `evaluate` refuses the study and names the row. Undo brings the link back. A study with a lost row can still be renamed or repaired row by row, and what was wrong before lets no new mistake in, neither on that row nor on another.
- **Parameters:** a rename is followed, and a user parameter in use is not deleted. When a feature is deleted, its own parameters (`d5`) go with it. While a study reads such a name, SolidCraft gives it to no other dimension.
- **One state of the design:** a drawing view fixed to another configuration, position or exploded view is refused, because the sum would mix two assemblies.
- **Repeatable results:** the reply lists the values used, the configuration, the method, the calculation's version and a checksum of the inputs.

**File format:** designs get a list `tolerance_studies` (`crates/doc/src/format/pending/tolerance-studies.rs`). An entry is the definition `evaluate` takes, with permanent row ids. Older designs open unchanged. In a design from a newer version that uses a kind of row this one does not know, the studies are left out with a warning and written back when saving. Fields this version does not know go back to the row with the same text id, even after it was moved or renamed (`crates/format/src/newer.rs`); numeric ids work as before. A damaged study in a design of this version is an error on opening, the same rule as for annotations. A design holds at most 200 studies.

**Questions 2 and 3 of the concept are still open.** This follows the recommended answers: studies are a list of their own in the design, and there is no new mode or window. The record is one field and one file, so the place can still change before a release.

`inspect.tolerance_stack` reads its parameters and drawing dimensions through the same code now (`tolerance_source.rs`).

Part of #36587

Changes a default: no

## Validation

At 0210832810:

- `solidcraft-engine --test integration`, filter `tolerance_`: 59 passed, 0 failed.
- `solidcraft-engine --lib`: `hostile_params_never_panic` passed, `schema_defaults_are_valid` passed, filter `tolerance`: 62 passed.
- `solidcraft-doc`, filter `tolerance_study`: 7 passed. `solidcraft-feature-tolerance`: 7 passed.
- `solidcraft-format`, filter `newer`: 14 passed (run on the working copy committed as 0210832810).
- Clippy with `-D warnings`: clean for the libraries of `solidcraft-format`, `solidcraft-feature-tolerance`, `solidcraft-doc`, `solidcraft-engine` and `solidcraft-ui-egui`, and for the engine integration tests.

The tests cover a study with a live parameter that is saved, reopened and evaluated again; a lost source that names its row; an older design that opens unchanged; and one undo that takes back one edit.

| Study | Expected | Measured |
|---|---|---|
| Span 30 ±0.3 mm less insert 29.6 ±0.4 mm, limits 0 and 1 mm | -0.3 to 1.1 mm, both limits missed | -0.3 to 1.1 mm, violated |
| Parameter `span` changed to 30.4 mm, same request | 0.1 to 1.5 mm, upper limit missed | 0.1 to 1.5 mm, violated |

## Screenshots of the behavior (when observable)

Commands only, no window. One pass with the full replies: create a study, evaluate it, change its source, evaluate it again.

<details><summary>Requests and replies</summary>

The design has a parameter `span` of 30 mm.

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
  "calculation_version": 1,
  "input_checksum": "ae1f8363ea0f6842f30dc2626bb331280f08cd0a51c70028486b7f34c8d6b4f2",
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
  "method": "worst_case",
  "name": "Insert in housing",
  "satisfied": false,
  "study": 1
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
  "display_value": 30.4,
  "errors": [],
  "expression": "30.4 mm",
  "name": "span",
  "recomputed": 0,
  "restored": 0,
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
  "calculation_version": 1,
  "input_checksum": "63c93853099d6f9cf078eac5453feaee422c23822f515c1a1b03609ba4b5fb45",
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
  "measures": [
    {
      "contributions": [
        {
          "factor": 1.0,
          "name": "Housing span",
          "nominal": 30.4,
          "size_at_lower": 30.099999999999998,
          "size_at_upper": 30.7,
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
        "lower": 0.0999999999999972,
        "upper": -0.4999999999999971
      },
      "name": "Assembly gap",
      "nominal": 0.7999999999999972,
      "required": {
        "lower": 0.0,
        "upper": 1.0
      },
      "status": "violated",
      "violations": [
        {
          "actual": 1.4999999999999971,
          "by": 0.4999999999999971,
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
              "size": 30.7,
              "variable": "housing"
            }
          ],
          "limit": "upper",
          "nominal_outside": false,
          "required": 1.0
        }
      ],
      "worst_case": {
        "lower": 0.0999999999999972,
        "upper": 1.4999999999999971
      }
    }
  ],
  "method": "worst_case",
  "name": "Insert in housing",
  "satisfied": false,
  "study": 1
}
```

</details>

## Integration status

Stacked on the pull request for `tolerance.study.evaluate`, merged in at 602d1721e1; please merge that one first. Upstream `main` was read at 0b976da3bc; it has no tolerance studies yet.
