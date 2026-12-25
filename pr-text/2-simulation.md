Title: Tolerance studies: a repeatable simulation counts how assemblies end and how sure that is

## Change

A tolerance study says how the gap between parts varies. This adds the read-only command `tolerance.study.simulate`: it takes the same study as `tolerance.study.evaluate`, draws random parts from their processes, builds every measure from the same parts and counts how the attempts end.

- **Ends counted apart:** good, outside (below or above), not assembled, and unsolved, when the calculation found no answer. Unsolved attempts count neither way, so the yield is a range: 90 good, 5 outside, 3 not assembled and 2 unsolved of 100 give 90 % to 92 %. An assembly that fails two measures counts once.
- **No failure is not no risk:** the reply gives the range of failure rates that the counts leave possible, at 95 % confidence by default. Zero failures in 10,000 attempts still allow 299.5 ppm, shown beside the zero.
- **Repeatable:** a random value depends on the seed, the attempt and the variable's own draw number, made from its id. Reordering, renaming or adding variables changes no other part, and neither does splitting the work into batches.
- **Cancelled:** a cancelled run ends with an error and has no counts that could be taken for a pass.

`inspect.tolerance_stack` keeps its own order of random values.

The counts and their ranges are in `solidcore/crates/cad-geom/src/trial_counts.rs`, the run in `crates/feature-tolerance/src/study/simulation.rs`. An equation kind now also gives the value for one assembly (`EquationKind::value`), and can answer that the parts do not go together or that it found no solution. A sum always has a value, so with today's equations these two counts are 0.

Decisions for review:

- The command has its own order of random values, as the concept recommends.
- The range is two-sided. When no attempt failed (or all did), one end is certain and the other has the whole confidence; `one_sided` says so.
- A size with the process `limits_only` cannot be drawn. The run is refused, naming the row.
- At most 500,000 attempts, as today, and fewer for very large studies. The refusal says how many.
- Two variables with the same draw number are refused, because they would vary together.
- Desktop: the command runs on a copy of the design, beside the window.

Part of #36593

Changes a default: no

## Validation

Run without solidcore (`--no-default-features`, the kernel-less build, `ci` profile), because the build machine has too little memory for the kernel:

- `crates/feature-tolerance`: 22 passed, 0 failed.
- `tolerance_simulation` tests of the engine: 6 passed; `tolerance_study`: 13 passed.
- `cad-geom`'s statistics tests (spread, counts, failure limits, tails, correlation, sums): 40 passed.
- `cargo fmt --check`: clean. Clippy with `-D warnings`: clean for `feature-tolerance` and the `cad-geom` library. The engine library is clean apart from one unused method in the plugin code, which only the kernel-less build reports.
- `cargo xtask layers`, `mesh-decisions`, `lists`, `skills`, `app-geometry` and `i18n --no-registry`: passed.
- 8 `inspect.tolerance_stack` tests that measure a real body could not run in that build ("this build has no geometry kernel"); the other 18 pass. This change does not touch that command's code.
- `a_number_a_mode_ignores_is_not_bounded_in_the_schema` fails in that build ("the axis is zero"); it was not run with the kernel. The other 10 schema coverage tests pass.
- Not run: the full `cargo xtask ci`, `cargo xtask wasm`, the UI tests, `hostile_params_never_panic`, and anything with the real kernel.

Expected and measured:

- 90 good, 5 outside, 3 not assembled, 2 unsolved of 100: 90 % to 92 % good.
- 0 of 10,000 failed: 1 - 0.05^(1/10000) = 299.53 ppm. 81 of 10,000: 0.64 % to 1.01 %.
- 200,000 attempts at the example agree with the closed form (8,198 ppm below, 159 ppm above, mean 0.4, sigma 0.166667) within five standard errors.
- The same seed gives identical counts, values and quantiles in batches of 1, 7, 999 and 1,024, and with the variables in another order.

## Screenshots of the behavior (when observable)

None: a read-only command without a window. Its reply to the example:

```json
{
  "assembly": {
    "failed_ppm_at_least": 5726.273251993798,
    "failed_ppm_at_most": 9170.022443979662,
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
        "failed_ppm_at_least": 5726.273251993798,
        "failed_ppm_at_most": 9170.022443979662,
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

## Integration status

Commit a921631634, stacked on `claude/tolerance-process-kinds` (61c0a84317). All tests named above for the crates ran on this commit or its parent, whose only difference is one line of a test. It merges without conflicts into upstream `main` 757210624b. Newer commits of PR 40179 are not merged yet. Open upstream PRs were not checked: the PR list was not readable from that session.
