# Follow-up for the review of #45805

Commit: `74cabced1658d7237ee8e3235f16df4c9f4dce53`, one commit directly on `8c31ed350630d5be50ac8406d31b1df48ef1be92`. `main` was not merged.

## Replies

**5114497933** (`crates/engine/src/cmd/machinability.rs`)

> Fixed in 74cabced16: a stop, a failure or an internal error of the kernel now keeps its kind in both calls. The first call still reports what the kernel refuses in the request as invalid parameters, such as a setup with no direction or a mesh body, because a plain `?` there would have lost that; tests hold both sides.

**5114497937** (`skills/solidcraft-checking/reference/check-loop.md`)

> Fixed in 74cabced16: the text now says that `inspect.thickness` looks only at points of the display mesh, along the inward normal or with the ball method, so a thinner spot between them can be missed. The command's own description and the schema did not make the claim.

## Validation: additions

At `74cabced16` (Linux):

- `solidcraft-engine`, integration, the tests of this command and its schema: 25 passed, 0 failed. One is new (a stop at the drill points is no wrong parameter), two are extended (each bad call, and a named mesh body, must be refused as invalid parameters).
- `solidcraft-engine`, library, the tests in this command's file: 2 passed, 0 failed. One is new (only a request the kernel refuses is a wrong parameter; an internal error, a stop and a failure keep their kind).
- `solidcraft-mcp`, the tests of the skill texts: 14 passed, 0 failed.
- Checked against the code without them: with the old conversion at the drill points the new integration test fails, and with a plain `?` at the first call the two extended tests fail.
- Clippy with `-D warnings`: clean for the library of `solidcraft-engine` with all lints, and for every test target of it in three parts as before (918 files with 21603 tests, the lints for unused code off in the parts).
- `cargo xtask` `fmt --check`, `lists` and `layers`: no findings.

The numbers in the PR text for the other crates are from `8c31ed3506`; this commit does not touch them. In "Not run", "the tests of `solidcraft-mcp`, whose skill text changed by one sentence" becomes "the tests of `solidcraft-mcp` other than those of the skill texts".
