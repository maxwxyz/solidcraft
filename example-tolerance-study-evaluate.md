# One gap, one limit violated

A housing of 30 ±0.3 mm less an insert of 29.6 ±0.4 mm must leave 0 to 1.2 mm. The upper limit is met with 0.1 mm to spare. The lower one is missed by 0.3 mm, with the insert at 30 mm and the housing at 29.7 mm.

The program was built from commit 37cce88708. The command's own code is the same in 89cf03b4c2.

Request, passed to `solidcraft-cli exec tolerance.study.evaluate`:

```json
{
  "definition": {
    "name": "Insert in housing",
    "variables": [
      {
        "id": "housing",
        "name": "Housing span",
        "nominal": {
          "expression": "30 mm"
        },
        "limits": {
          "deviations": {
            "lower": "-0.3 mm",
            "upper": "0.3 mm"
          }
        }
      },
      {
        "id": "insert",
        "name": "Insert",
        "nominal": {
          "expression": "29.6 mm"
        },
        "limits": {
          "deviations": {
            "lower": "-0.4 mm",
            "upper": "0.4 mm"
          }
        }
      }
    ],
    "measures": [
      {
        "id": "gap",
        "name": "Assembly gap",
        "equation": {
          "linear": [
            {
              "variable": "housing",
              "factor": 1
            },
            {
              "variable": "insert",
              "factor": -1
            }
          ]
        },
        "requirement": {
          "lower": "0 mm",
          "upper": "1.2 mm"
        }
      }
    ]
  }
}
```

Reply, as printed:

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
        "upper": 0.10000000000000142
      },
      "name": "Assembly gap",
      "nominal": 0.3999999999999986,
      "required": {
        "lower": 0.0,
        "upper": 1.2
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
        }
      ],
      "worst_case": {
        "lower": -0.3000000000000014,
        "upper": 1.0999999999999985
      }
    }
  ],
  "name": "Insert in housing",
  "satisfied": false
}
```
