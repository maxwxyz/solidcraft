# Drawings: centre lines, weld symbols and tolerances of one drawing can follow different standards

### What are you trying to do

When I set a drawing to ISO or ASME, I expect everything on it to follow that choice. Today three rules decide, and they don't know about each other:

| On the drawing | Decided by | Code |
|---|---|---|
| Tolerances, direction of dimension text, height of view labels | the drawing's standard, else the size of the first sheet | [`gdt.rs:268`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/gdt.rs#L268) |
| Dashes of centre marks and centre lines, line width of the projection symbol | only the size of the sheet each one is on | [`drawing_scene.rs:3574`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/drawing_scene.rs#L3574), [`drawing_scene_marks.rs:633`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/drawing_scene_marks.rs#L633) |
| Weld symbols (new in #33763) | whether the number profile's id is exactly `asme_y14_5` | [`weld.rs:40`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/weld.rs#L40) |

What follows from that:

1. **A chosen standard doesn't reach the centre lines.** A drawing set to ISO on an ANSI B sheet draws centre lines with the pattern for other paper. A drawing with one A3 and one ANSI sheet has both patterns.
2. **A company profile loses AWS.** If someone copies the ASME profile and gives it an id of its own, its drawings show ISO 2553 weld symbols. Nothing warns about it.
3. **Design and drawing can contradict each other.** A design with `weld.standard` set to AWS shows ISO weld symbols on a drawing with an ISO profile. #29347 set one weld standard per design so that they never mix.

### How you imagine it working

1. **The profile says which weld symbols it uses**, in a field of its own (`iso2553_2019_a`, `iso2553_2019_b`, `aws_a2_4_2020`). A copy keeps it. The id is only a name.
2. **The design's weld standard wins** when it is set. The profile decides only in a design without one. A drawing that shows a different one because someone chose so is listed by the drawing check.
3. **Centre lines and the projection symbol follow the drawing's standard**, not the paper. The paper only decides when the drawing has no standard, as for tolerances.

**Old drawings must look the same.** A drawing saved before this keeps its centre line pattern. The step for border zones did the same (`crates/doc/src/drawing/format/v32/drafting-border-zones.rs`): it saves the old look where the new rule would change it.

**Timing.** Weld symbols on drawings are saved by [`weld-annotations.rs:1`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/format/pending/weld-annotations.rs#L1), which no release had shipped when I checked. Points 1 and 2 are easy before that release. After it, old files need care.

**Commands.** No new command. `drawing.set` takes the field as part of the profile. `drawing.check` reports a drawing whose weld symbols differ from the design's.

### How to check

- [ ] ISO chosen on an ANSI B sheet: centre lines have the ISO pattern. ASME chosen on A3: the other one.
- [ ] A drawing saved by the last release looks the same after opening, also with a chosen standard on "the other" paper.
- [ ] A copy of the ASME profile with the id `shop` still draws AWS weld symbols.
- [ ] `weld.standard` AWS with an ISO number profile: the drawing shows AWS, or the check names the difference if ISO was chosen for that drawing.
- [ ] One undo brings everything back.

### Where the work goes

`crates/doc/src/drafting_profile.rs` and `crates/doc/src/drawing/weld.rs` for the weld symbols, `crates/engine/src/drawing_scene.rs` and `drawing_scene_marks.rs` for the lines. Two pull requests, one topic each. The weld part should go first and be agreed with the author of #33763.

### Related

Part of the "Standards" collecting issue. #33763 and #24180 (W42, W138), #29347, #33961 (the same problem for tolerances, solved), #27003.

Checked by reading `main` at `47d91ba1d8`.
