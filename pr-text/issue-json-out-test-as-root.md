Title: CLI test for an unwritable --json-out file fails when the tests run as root

## What happens

`json_out::json_out_does_not_replace_a_file_the_caller_cannot_write` in `apps/solidcraft-cli/tests/json_out.rs` fails when the test suite runs as root, as it does in many containers:

```
assertion `left == right` failed:
  left: Some(0)
 right: Some(1)
```

The test sets the file to mode `0464` and expects `eval --json-out` to be refused. Root may write any file whatever its mode, so the program writes it and exits with 0. The program is right; only the test's assumption does not hold.

## Expected

The test passes as root, or is skipped there. Trying to open the file for writing first, and returning early when that succeeds, needs no platform call.

## Steps

1. In a Linux container, as root (`id -u` prints 0), run `cargo test -p solidcraft-cli --test integration json_out`.

## Checked

Seen on Linux x86-64 on branch `claude/thin-revolve-and-sweep`. `json_out.rs` there is the same as in its base `5bd6eb14b8`. The test was not run on that base or on the latest `main`.
