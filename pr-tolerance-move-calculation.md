Title: Tolerance stack: the calculation lives in a crate of its own, with every result unchanged

## Change

`inspect.tolerance_stack` adds up the tolerances of a chain of parts, such as a pin in a bore, and says whether they can bind. Its calculation sat inside the engine's command, mixed with reading the design, so nothing else could use it.

It moves to a new crate, `crates/feature-tolerance`, which takes plain numbers and knows no design and no JSON. Seeded samples, percentiles and the normal probability move to the open maths crate `cad-geom`. The command still reads the request, looks up parameters and drawing dimensions, and writes the reply.

Requests, replies and error messages stay the same to the last digit.

Decisions:

- The new crate follows the recommended answer to question 1 of the concept in #36586. The maintainers have not answered it yet. If the calculation should stay in the engine, `stack.rs` moves back as one file.
- The standard deviation of a tolerance has one formula, `ProcessKind::sigma`, and `SplitMix64` one step and one mixing function. Both come from the branch `claude/tolerance-spread-maths` (#40179), which this one contains. The command keeps its own order of random draws, because the published results depend on it.

The tests that pin whole replies are part of this branch. Two of them now expect the wording that `main` gives every command for a value of the wrong type.

Part of #36586

Changes a default: no

## Validation

| What ran | Commit | Result |
|---|---|---|
| Engine tests for `inspect.tolerance_stack`: whole replies, seeded runs, refusals, schema | 5c4aaba5cb | 26 passed |
| 301 requests to the built program, 56 of them refused, compared byte for byte with the command's code from `main` | 7d454114cf | 301 identical |
| `cad-geom` unit tests, run with the follow-up branch's one extra module | cbb357cc2f | 660 passed, 1 ignored (a timing) |
| Clippy with `-D warnings` for `solidcraft-feature-tolerance` | 6f773e9774 | clean |

The byte comparison ran before the standard deviation and the random generator were merged into one implementation each. The pinned replies, which compare numbers to the last bit, ran after it. For the comparison, `tolerance_stack.rs` from `main` was built in the otherwise same tree.

Not run here: Clippy for the engine and the wasm build.

## Screenshots of the behavior (when observable)

None: nothing visible changes. The example from #36583, 30 ±0.3 mm less 29.6 ±0.4 mm, before and after:

```text
$ solidcraft-cli exec inspect.tolerance_stack '{"contributors":[{"name":"Housing","nominal":30,"tolerance":0.3},{"name":"Insert","nominal":29.6,"tolerance":0.4,"sign":-1}]}'
nominal 0.3999999999999986, worst case -0.3000000000000014 to 1.0999999999999985, binds: true
```

## Integration status

Contains upstream `main` at 5b14efd7fd and `claude/tolerance-spread-maths` at c161dcd0f2.
