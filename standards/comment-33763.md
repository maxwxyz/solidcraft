One thing to settle before the release that first saves these weld symbols.

`drawn_convention` ([`weld.rs:40`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/weld.rs#L40)) decides between ISO 2553 and AWS A2.4 by the id of the drawing's number profile: `asme_y14_5` gives AWS, everything else ISO. Read at `47d91ba1d8`.

Two results that people won't expect:

1. **A copy of the ASME profile loses AWS.** A company that saves its own version under another id gets ISO symbols on its drawings, without a message.
2. **The design's own choice isn't asked.** #29347 gave each design one weld standard, so that symbols never mix. With `weld.standard` set to AWS and an ISO profile, the model shows AWS and the drawing ISO.

**Suggestion**

- The profile gets a field for its weld symbols. The built-in ASME profile says AWS, the ISO ones say ISO 2553 A. A copy keeps the field.
- If the design has a weld standard, the drawing uses it. The profile decides only when the design has none.
- `drawing.check` names a drawing that differs.

The format file `weld-annotations.rs` is still in the pending folder, so no saved design depends on today's rule yet. After the release the same change would need a step for old files.

The wider picture (centre lines follow the paper, tolerances follow the drawing's standard) is in the issue "Drawings: centre lines, weld symbols and tolerances of one drawing can follow different standards".
