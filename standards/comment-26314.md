A small addition from looking at how a design could follow one standard (collecting issue: "Standards"). It needs no change to the plan here, only two fields and a rule.

**1. "Show me only the standards I use."**

Two comments above ask for this: parts of the other region in the way, and switches for sets of standards. Entries already have a `standard` field. What is missing is something to filter by, because `ISO 4762`, `DIN 125` and `ASME B18.2.1` don't sort into groups by themselves.

- Give an entry a `family`: `iso`, `asme`, `jis`, `gb`, `gost`, or none for data without a standard.
- The picker starts with the family the design uses and shows the others with one click. Today Insert Part does this by units ([`parts_gallery.rs:90`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/parts_gallery.rs#L90)) and counts GOST as metric.
- It only changes the order. Searching for a part finds it in every family.

**2. A company's standard as one entry.**

Drafting profiles are the last step of the migration list here. A company's whole choice fits the same shape: tolerances, number profile, weld symbols and weld limits, each with its edition. One library file can then hold the shop's profile, sheet rules, hole presets and standard. The rules above apply as they are: the design keeps a full copy with id and revision, and Update shows the differences first.

**3. An entry copied from a standard has to say so.**

If someone copies the ASME profile and renames it, SolidCraft must still know that it is ASME. Today weld symbols on drawings go by the profile's id, so a renamed copy silently changes to ISO ([`weld.rs:40`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/weld.rs#L40)). A field `based_on` with the id and edition of the original solves that for every type of entry.
