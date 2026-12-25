# Example: insert in housing

Made with commit 055a95ae86. Request, the same `definition` for both commands:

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
          "expression": "30 mm"
        },
        "process": {
          "normal": {
            "cp": 1
          }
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

`tolerance.study.evaluate`:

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
      "name": "gap",
      "nominal": 0.3999999999999986,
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
  ],
  "satisfied": false
}
```

`tolerance.study.simulate` (default 10,000 trials, seed 42):

```json
{
  "assembly": {
    "failed_ppm_at_least": 5726.27325199517,
    "failed_ppm_at_most": 9170.022443977994,
    "failed_ppm_max": 7300.0,
    "failed_ppm_min": 7300.0,
    "good": 9927,
    "good_percent_max": 99.27,
    "good_percent_min": 99.27,
    "good_percent_of_solved": 99.27,
    "not_assembled": 0,
    "one_sided": false,
    "outside": 73,
    "unsolved": 0
  },
  "completed": 10000,
  "confidence": 0.95,
  "generator": "splitmix64-by-draw-number-1",
  "measures": [
    {
      "above": 1,
      "below": 72,
      "counts": {
        "failed_ppm_at_least": 5726.27325199517,
        "failed_ppm_at_most": 9170.022443977994,
        "failed_ppm_max": 7300.0,
        "failed_ppm_min": 7300.0,
        "good": 9927,
        "good_percent_max": 99.27,
        "good_percent_min": 99.27,
        "good_percent_of_solved": 99.27,
        "not_assembled": 0,
        "one_sided": false,
        "outside": 73,
        "unsolved": 0
      },
      "id": "gap",
      "name": "gap",
      "required": {
        "lower": 0.0,
        "upper": 1.0
      },
      "values": {
        "max": 1.0023655984343094,
        "mean": 0.40026775541408727,
        "min": -0.21156113299229418,
        "p01": 0.01642723065229994,
        "p05": 0.12839757893457335,
        "p50": 0.40096054750448573,
        "p95": 0.6736657919964912,
        "p99": 0.7815260009674201,
        "std_dev": 0.16587381489651803
      }
    }
  ],
  "name": "Insert in housing",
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
  ],
  "seed": 42,
  "trials": 10000
}
```
