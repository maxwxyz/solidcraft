> **Working note, not for the PR.** Complete: nothing is running or left to do for 34cb24d55c. The rest of this file is the full PR text.

# Tolerance studies: a case checks a saved study in another configuration, position or with other sizes

## Change

The same gap often has to be checked more than once: with a tighter insert, in the long version, with the lid open. Until now each needed a study of its own, and every correction had to be repeated in all of them. A saved study can now have cases, and a case saves only what differs.

- **A case** may name a configuration, a position of the joints (or a step of a motion study), and other sizes or limits for single variables. Everything else follows the study.
- **Checking one:** `{"study": "Insert in housing", "case": "tighter"}`. The study itself is the base case.
- **The design never changes:** configuration and position are put on a copy, as a drawing view does it, and all rows are read on that copy. The reply gives the joint values used and the features that fail only in that configuration.
- **Drawing dimensions are judged in the case:** a case may measure geometry that only its configuration has. `create`, `edit` and `inspect` look at the copy. `list` builds no copies and counts such cases as `unchecked_cases`, beside the `lost_cases`.
- **Lost cases:** when a configuration, joint or motion study is deleted, `inspect` and `list` show the case as lost and `evaluate` refuses it by name. The study and its other cases still work.
- **Editing:** `add_case`, `edit_case`, `move_case` and `remove_case` in `tolerance.study.edit`, one undo step an edit. An edit that reaches a case is checked in that case, and a refusal names it. `inspect` with a `case` shows how the rows stand in it.

**File format:** a saved study gets an optional list `cases` (`crates/doc/src/format/pending/tolerance-study-cases.rs`), at most 64. Studies without it are saved as before.

One evaluation checks one case, as the concept has it for the first version.

Part of #36587

Changes a default: no

## Validation

At 34cb24d55c:

- `solidcraft-engine --test integration`, filter `tolerance`: 69 passed, 0 failed.
- `solidcraft-engine --test integration`, filters `schema`, `drawing_view`, `component_extract`, `cmd::script`, `hostile` and `a_number_a_mode_ignores`: 883 passed, 0 failed.
- `solidcraft-engine --lib`: `hostile_params_never_panic` passed, `schema_defaults_are_valid` passed, filter `tolerance`: 62 passed.
- `solidcraft-doc`, filter `tolerance_study`: 9 passed; filter `newer_file`: 14 passed. `solidcraft-feature-tolerance`: 7 passed.
- `cargo fmt --all --check`: clean.
- Clippy with `-D warnings`: clean for the libraries of `solidcraft-format`, `solidcraft-feature-tolerance`, `solidcraft-doc`, `solidcraft-engine` and `solidcraft-ui-egui`, and for the engine integration tests.

| Case | Expected | Measured |
|---|---|---|
| Lid 2.2 ±0.3 mm from the wall, closed (example below) | 1.9 to 2.5 mm, met | 1.9 to 2.5 mm, met |
| The same lid opened by 90°, 2 mm thick | -0.1 to 0.5 mm, touches | -0.1 to 0.5 mm, violated by 0.1 |
| Housing 30 ±0.3 mm less insert 29.6 ±0.4 mm | -0.3 to 1.1 mm | equal within 1e-12 |
| The same with an insert of ±0.2 mm | -0.1 to 0.9 mm | equal within 1e-12 |
| Housing 40 mm in configuration `Long`, insert 29.5 mm | 10.5 mm | 10.5 mm |
| A rib of 12 mm that only its configuration has, insert 29.5 mm | -17.5 mm | -17.5 mm |
| Leaf hinged on a plate, 40 mm flat, turned by 45° | 20 + 18/√2 mm | equal within 1e-6 mm |
| The same turned by 90° | 18 mm | equal within 1e-6 mm |

## Screenshots of the behavior (when observable)

Commands only, no window. One pass with the full replies: a lid that clears its housing closed and touches it open.

<details><summary>Requests and replies</summary>

A lid 20 mm deep and 2 mm thick lies on a housing and is hinged at its back edge, 2.2 mm in front of a wall of the housing. A drawing dimension measures from the lid's rear top corner to the wall. Lid and wall together may be off by 0.3 mm. Closed, 2.2 ±0.3 mm are left. Opened by 90°, the lid's thickness stands towards the wall and 0.2 ±0.3 mm are left, so in the worst case it touches.

`tolerance.study.create`

```json
{
  "cases": [
    {
      "id": "open",
      "name": "Lid open",
      "pose": [
        {
          "joint": "Hinge",
          "values": [
            90
          ]
        }
      ]
    }
  ],
  "definition": {
    "measures": [
      {
        "equation": {
          "linear": [
            {
              "factor": 1,
              "variable": "clearance"
            }
          ]
        },
        "id": "gap",
        "name": "Gap at the wall",
        "requirement": {
          "lower": "0 mm"
        }
      }
    ],
    "name": "Lid to wall",
    "variables": [
      {
        "id": "clearance",
        "limits": {
          "deviations": {
            "lower": "-0.3 mm",
            "upper": "0.3 mm"
          }
        },
        "name": "Lid to wall",
        "nominal": {
          "drawing_dimension": {
            "dimension": "abva59rs4qgkb",
            "drawing": "dzkrqehehs0fv"
          }
        }
      }
    ]
  }
}
```

replies

```json
{
  "cases": [
    "open"
  ],
  "measures": [
    "gap"
  ],
  "name": "Lid to wall",
  "study": 7,
  "variables": [
    "clearance"
  ]
}
```

Closed, as designed:

`tolerance.study.evaluate`

```json
{
  "study": "Lid to wall"
}
```

replies

```json
{
  "calculation_version": 1,
  "input_checksum": "27dc1d5dfc9a19fec9b86dc517c4cd4a1eb7aba9d42d394573c3956e3455aa8b",
  "inputs": [
    {
      "lower": -0.3,
      "name": "Lid to wall",
      "nominal": 2.1999999999999993,
      "upper": 0.3,
      "variable": "clearance"
    }
  ],
  "measures": [
    {
      "contributions": [
        {
          "factor": 1.0,
          "name": "Lid to wall",
          "nominal": 2.1999999999999993,
          "size_at_lower": 1.8999999999999992,
          "size_at_upper": 2.499999999999999,
          "to_lower": -0.3,
          "to_upper": 0.3,
          "variable": "clearance"
        }
      ],
      "id": "gap",
      "margins": {
        "lower": 1.8999999999999992
      },
      "name": "Gap at the wall",
      "nominal": 2.1999999999999993,
      "required": {
        "lower": 0.0
      },
      "status": "met",
      "violations": [],
      "worst_case": {
        "lower": 1.8999999999999992,
        "upper": 2.499999999999999
      }
    }
  ],
  "method": "worst_case",
  "name": "Lid to wall",
  "satisfied": true,
  "study": 7
}
```

Open:

`tolerance.study.evaluate`

```json
{
  "case": "open",
  "study": "Lid to wall"
}
```

replies

```json
{
  "calculation_version": 1,
  "case": {
    "id": "open",
    "joints": [
      {
        "joint": 6,
        "name": "Hinge",
        "values": [
          90.0
        ]
      }
    ],
    "name": "Lid open"
  },
  "input_checksum": "e21c0dce40f7701918c184c07767ca4b53912056d354f8afebb3e329091a75e5",
  "inputs": [
    {
      "lower": -0.3,
      "name": "Lid to wall",
      "nominal": 0.1999999999999993,
      "upper": 0.3,
      "variable": "clearance"
    }
  ],
  "measures": [
    {
      "contributions": [
        {
          "factor": 1.0,
          "name": "Lid to wall",
          "nominal": 0.1999999999999993,
          "size_at_lower": -0.1000000000000007,
          "size_at_upper": 0.4999999999999993,
          "to_lower": -0.3,
          "to_upper": 0.3,
          "variable": "clearance"
        }
      ],
      "id": "gap",
      "margins": {
        "lower": -0.1000000000000007
      },
      "name": "Gap at the wall",
      "nominal": 0.1999999999999993,
      "required": {
        "lower": 0.0
      },
      "status": "violated",
      "violations": [
        {
          "actual": -0.1000000000000007,
          "by": 0.1000000000000007,
          "causes": [
            {
              "at": "lower",
              "name": "Lid to wall",
              "shift": -0.3,
              "size": -0.1000000000000007,
              "variable": "clearance"
            }
          ],
          "limit": "lower",
          "nominal_outside": false,
          "required": 0.0
        }
      ],
      "worst_case": {
        "lower": -0.1000000000000007,
        "upper": 0.4999999999999993
      }
    }
  ],
  "method": "worst_case",
  "name": "Lid to wall",
  "satisfied": false,
  "study": 7
}
```

</details>

## Integration status

Stacked on the pull request that saves the studies; please merge that one first. Upstream `main` was read at 0b976da3bc; it has no tolerance studies yet.
