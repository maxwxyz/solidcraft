# Inch designs: holes, threads, sheet metal, plastic, frames and gears still start with metric sizes

### What are you trying to do

I work in inches. Insert Part offers inch fasteners first and the sheet metal library shows gauges. That works because both look at the design's units. Most other tools don't, so I change the same things every time:

| Tool | Starts with, also in an inch design | Code |
|---|---|---|
| Hole | M5 tapped, M4 clearance | [`dialogs.rs:934`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/dialogs.rs#L934) |
| Thread | the ISO coarse size that fits the face | [`features.rs:475`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/cmd/features.rs#L475) |
| Sheet metal rule | "Steel (mm)", 2.5 mm | [`sheet.rs:244`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/sheet.rs#L244) |
| Plastic rule | the first metric rule, although three inch rules exist | [`plastic.rs:58`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/plastic.rs#L58) |
| Frame member | 40 × 40 × 3 mm tube | [`dialogs_frame.rs:577`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/dialogs_frame.rs#L577) |
| Frame end plate | M16 bolts | [`dialogs_end_plate.rs:159`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/dialogs_end_plate.rs#L159) |
| Gear | module 2, no diametral pitch | [`dialogs_gear.rs:44`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/dialogs_gear.rs#L44) |

### How you imagine it working

- **One question, asked in one place:** does this design start with metric or inch parts? The answer comes from the units, as for fasteners today. Later it can come from the design's standard. Each tool asks the same function instead of having a rule of its own.
- **It only changes what is offered first.** Metric and inch stay available in every design. Nothing that exists changes.
- **Where SolidCraft has no inch data, the tool stays metric.** There are no inch frame sections and no diametral pitch yet. Rounding a metric size to inches would be worse than showing it.
- **The value used is always saved.** Today a thread leaves its series out of the file when it is ISO metric coarse ([`thread_forms.rs:87`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/thread_forms.rs#L87)). That must keep meaning ISO metric coarse for ever, or old designs change. So an inch default is written out in full.
- **Scripts don't change.** A command called without a size keeps its present default, unless the maintainers decide otherwise. Only the windows start with another value.

A possible order, one pull request each: hole and thread windows → plastic rule → sheet rule → frame and gear, when there is inch data.

### Question for the maintainers

This changes what the tools offer first in inch designs. **Is that wanted for all tools in the table, or only for holes and threads?** I recommend holes, threads and plastic first, because the inch data exists. Each pull request needs its own line `Changes a default: …`.

### How to check

- [ ] New inch design: Hole offers a Unified thread, Thread a Unified size, Plastic an inch rule.
- [ ] New millimetre design: every tool starts exactly as today.
- [ ] A design saved by the last release keeps every thread, hole and rule, also an inch design with an omitted thread series.
- [ ] Changing the units changes only what is offered next, no feature.
- [ ] `solid.thread` and `solid.hole` without a size give the same result as before.

### Not part of this

Inch tables themselves: clearance holes and heads (#32100, #24367, #32114), fasteners (#10316, #27158), frame sections (#34789).

### Related

Part of the "Standards" collecting issue. #6112 asks for this for thread pitches. #7407 is about the numbers in the windows, not the sizes.

Checked by reading `main` at `47d91ba1d8`.
