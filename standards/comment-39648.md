A thought on the **Standard** row, because the drawing already has another setting with that name.

- `gdt_standard` says how tolerances are read, the direction of dimension text and the height of view labels. If nobody chose it, it follows the paper ([`gdt.rs:268`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/gdt.rs#L268)).
- The new row changes the `drafting_profile`: decimal mark, zeros, decimals, `4X` or `4×`.

If I choose "ASME Y14.5" in the new row on an A3 drawing, the numbers change to ASME, but tolerances and dimension text stay ISO. The row says "Standard", so people will think that both changed.

Two ways to avoid this, both small:

1. **Call the row "Number style"** and leave the standard out of this pull request. This fits its goal, dimension style.
2. Or show both values, and let one choice set both in one undo step.

I would take the first one here. A place that shows all standards of a design is a separate proposal (collecting issue: "Standards").

One more check that is worth a test: a drawing with a profile of its own, for example from a template, should show its own name in the row. It shouldn't be replaced by a built-in profile when only the number of decimals is changed.

Read in `main` at `47d91ba1d8` and in the description here, not tried in the app.
