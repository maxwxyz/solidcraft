# Drawings: a new drawing of an inch design starts with ISO tolerances and ISO numbers

### What are you trying to do

I model in inches. The tolerances on my model read by ASME, as they should. Then I make a drawing of it, and the drawing reads by ISO. I have to notice this and change it on every new drawing.

The reason: `drawing.create` starts from `iso-a3-part` or `iso-a2-assembly` when no template is named ([`template.rs:73`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/template.rs#L73)). It never looks at the design's units or the standard chosen on the model ([`drawing.rs:174`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/cmd/drawing.rs#L174)). A drawing without a choice then takes its standard from the paper ([`gdt.rs:268`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/gdt.rs#L268)), and A3 means ISO.

This is more than looks. The same size with a tolerance means something else: ASME Y14.5 Rule 1 limits the form of a feature of size too, while under ISO 8015 size and form are independent unless the drawing says otherwise.

### How you imagine it working

- **A new drawing takes the standard of the model it draws.** Chosen on the model, else from the units: millimetres ISO, inches ASME.
- If the paper would give another answer, the drawing saves the standard it starts with. That is what a drawing does already when its paper changes (`keep_standard`, [`gdt.rs:285`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/gdt.rs#L285)).
- **A template that names a standard or a number profile wins.** Someone chose that template.
- **Paper size and projection don't change.** An inch design still starts on ISO A3 in third angle until another template is chosen. They are separate questions (#32695, and the issue for ANSI sheets).
- If the model has components with different standards, the drawing takes the design's and the reply says so.
- **Existing drawings don't change.**

**Commands.** `drawing.create` returns `standard` and `source` (`template`, `model` or `units`). An optional `standard` sets it at once.

**Saved in the design:** `gdt_standard`, which exists. No new field.

### Question for the maintainers

This changes what a new drawing in an inch design starts with. **Should a new drawing follow the model?** I recommend yes. The other way is to keep the start as it is and only report the difference. For millimetre designs nothing changes, unless ASME was chosen on the model.

The pull request needs a line such as: `Changes a default: a new drawing of an inch design starts with ASME instead of ISO.`

### How to check

- [ ] Inch design, no template: the drawing's standard is ASME, dimensions show no trailing zeros in mm and `4X` for repeats, paper stays A3.
- [ ] Millimetre design: the saved drawing is the same as before this change.
- [ ] Millimetre design with ASME chosen on the model: ASME.
- [ ] A template with its own profile keeps it in every design.
- [ ] A design saved by the last release opens with its drawings unchanged.
- [ ] The app and a script give the same standard for the same design.

### Depends on

The maintainers' answer. It works without the other parts of the plan.

### Related

Part of the "Standards" collecting issue. #33961, #36548, #27003, #21830 (design templates).

Checked by reading `main` at `47d91ba1d8`.
