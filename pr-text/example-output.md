# Output of `tolerance.study.solve`

Replies of `solidcraft-cli run <script> --results --param-check strict`, unchanged.

## Exact shims

Request:

```json
{
  "definition": {
    "variables": [
      {
        "id": "gap",
        "nominal": {
          "expression": "0.5 mm"
        },
        "limits": {
          "deviations": {
            "lower": "-0.1 mm",
            "upper": "0.1 mm"
          }
        }
      },
      {
        "id": "shim",
        "name": "Shim",
        "nominal": {
          "expression": "0.25 mm"
        },
        "limits": "exact",
        "adjust": {
          "choices": [
            "0.20 mm",
            "0.25 mm",
            "0.30 mm"
          ]
        }
      }
    ],
    "measures": [
      {
        "id": "play",
        "name": "Remaining space",
        "equation": {
          "linear": [
            {
              "variable": "gap",
              "factor": 1
            },
            {
              "variable": "shim",
              "factor": -1
            }
          ]
        },
        "requirement": {
          "lower": "0.15 mm",
          "upper": "0.35 mm"
        }
      }
    ]
  },
  "find": "setting",
  "variable": "shim"
}
```

Reply:

```json
{
  "answer": {
    "best": 0.25,
    "choices": [
      {
        "misses_by": 0.050000000000000044,
        "size": 0.2,
        "works": false,
        "worst_case": {
          "lower": 0.19999999999999998,
          "upper": 0.4
        }
      },
      {
        "size": 0.25,
        "works": true,
        "worst_case": {
          "lower": 0.15,
          "upper": 0.35
        }
      },
      {
        "misses_by": 0.04999999999999999,
        "size": 0.3,
        "works": false,
        "worst_case": {
          "lower": 0.1,
          "upper": 0.30000000000000004
        }
      }
    ],
    "find": "setting",
    "sizes": {
      "lower": 0.25,
      "upper": 0.25
    }
  },
  "decided_by": [
    {
      "name": "gap",
      "variable": "gap",
      "width": 0.2
    }
  ],
  "kept_at_nominal": [],
  "measure": "play",
  "name": "Shim",
  "possible": true,
  "variable": "shim"
}
```

## Shims that vary by ±0.01 mm

Request:

```json
{
  "definition": {
    "variables": [
      {
        "id": "gap",
        "nominal": {
          "expression": "0.5 mm"
        },
        "limits": {
          "deviations": {
            "lower": "-0.1 mm",
            "upper": "0.1 mm"
          }
        }
      },
      {
        "id": "shim",
        "name": "Shim",
        "nominal": {
          "expression": "0.25 mm"
        },
        "limits": {
          "deviations": {
            "lower": "-0.01 mm",
            "upper": "0.01 mm"
          }
        },
        "adjust": {
          "choices": [
            "0.20 mm",
            "0.25 mm",
            "0.30 mm"
          ]
        }
      }
    ],
    "measures": [
      {
        "id": "play",
        "name": "Remaining space",
        "equation": {
          "linear": [
            {
              "variable": "gap",
              "factor": 1
            },
            {
              "variable": "shim",
              "factor": -1
            }
          ]
        },
        "requirement": {
          "lower": "0.15 mm",
          "upper": "0.35 mm"
        }
      }
    ]
  },
  "find": "setting",
  "variable": "shim"
}
```

Reply:

```json
{
  "answer": {
    "choices": [
      {
        "misses_by": 0.06,
        "size": 0.2,
        "works": false,
        "worst_case": {
          "lower": 0.19,
          "upper": 0.41
        }
      },
      {
        "misses_by": 0.010000000000000009,
        "size": 0.25,
        "works": false,
        "worst_case": {
          "lower": 0.14,
          "upper": 0.36
        }
      },
      {
        "misses_by": 0.059999999999999984,
        "size": 0.3,
        "works": false,
        "worst_case": {
          "lower": 0.09000000000000001,
          "upper": 0.31
        }
      }
    ],
    "closest": 0.25,
    "find": "setting"
  },
  "decided_by": [
    {
      "name": "gap",
      "variable": "gap",
      "width": 0.2
    },
    {
      "name": "Shim",
      "variable": "shim",
      "width": 0.02
    }
  ],
  "kept_at_nominal": [],
  "measure": "play",
  "name": "Shim",
  "possible": false,
  "short_by": 0.01999999999999999,
  "variable": "shim"
}
```

## A spring of 8.5 to 10 mm that must leave exactly 1 mm

Request:

```json
{
  "definition": {
    "name": "Spring seat",
    "variables": [
      {
        "id": "space",
        "name": "Space",
        "nominal": {
          "expression": "10 mm"
        },
        "limits": {
          "deviations": {
            "lower": "-1 mm",
            "upper": "1 mm"
          }
        }
      },
      {
        "id": "spring",
        "name": "Spring",
        "nominal": {
          "expression": "9 mm"
        },
        "limits": "exact",
        "adjust": {
          "from": "8.5 mm",
          "to": "10 mm"
        }
      }
    ],
    "measures": [
      {
        "id": "rest",
        "name": "Remaining space",
        "equation": {
          "linear": [
            {
              "variable": "space",
              "factor": 1
            },
            {
              "variable": "spring",
              "factor": -1
            }
          ]
        },
        "requirement": {
          "lower": "1 mm",
          "upper": "1 mm"
        }
      }
    ]
  },
  "find": "travel",
  "variable": "spring"
}
```

Reply:

```json
{
  "answer": {
    "choices": [],
    "find": "travel",
    "from": 8.0,
    "missing_between": 0.0,
    "missing_high": 0.0,
    "missing_low": 0.5,
    "to": 10.0
  },
  "decided_by": [
    {
      "name": "Space",
      "variable": "space",
      "width": 2.0
    }
  ],
  "kept_at_nominal": [],
  "measure": "rest",
  "name": "Spring",
  "possible": false,
  "variable": "spring"
}
```

## The tolerance left for the housing

Request:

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
          "upper": "1 mm"
        }
      }
    ]
  },
  "find": "tolerance",
  "variable": "housing"
}
```

Reply:

```json
{
  "answer": {
    "find": "tolerance",
    "nominal": 30.1,
    "sizes": {
      "lower": 30.0,
      "upper": 30.200000000000003
    },
    "tolerance": 0.10000000000000142,
    "width": 0.20000000000000284
  },
  "decided_by": [
    {
      "name": "Insert",
      "variable": "insert",
      "width": 0.8
    }
  ],
  "kept_at_nominal": [],
  "measure": "gap",
  "name": "Housing span",
  "possible": true,
  "variable": "housing"
}
```
