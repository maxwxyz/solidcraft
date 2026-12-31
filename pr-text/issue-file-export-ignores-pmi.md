# `file.export` ignores `pmi` and `ap242_edition` without a word

## Steps

1. Open a design with a datum or a tolerance frame.
2. Run `file.export` with `{"path": "part.step", "pmi": true, "ap242_edition": 3}`.

## Result

The file is written as Edition 1 and without PMI. The reply has no warning:

```json
{"bytes": 12991, "format": "Step", "path": "part.step"}
```

`file.export_step` with the same parameters writes Edition 3 with the PMI. In the command line program, `--param-check warn` names both keys as unknown, but the check is off by default.

## Expected

One of these:

- `file.export` passes the STEP options on to the STEP writer, as it already does with `stamp` and `sketch_curves`.
- `file.export` refuses them and names `file.export_step`.

Somebody who exports for a receiver that needs PMI otherwise finds out only when the file is opened there.

## Cause

`ExportParams` in `crates/engine/src/schema/file.rs` has neither key, and unknown keys are ignored. `main` (`aebc7b8a6f`) does not have them either, so none of the three pull requests causes this.

## Tested on

A local merge of #44985 (`e79c79d4da`), #44957 (`5efc33dd84`), #44562 (`894481d7a9`) and `main` (`aebc7b8a6f`), Linux. Not run on `main` alone.
