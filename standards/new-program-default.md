# Preferences: a start standard for new designs, also in settings profiles and company policy

### What are you trying to do

Our company works to one standard. I want every new design on every computer to start with it, without a checklist for each person.

Today the start values are personal and separate:

| Start value | Preference | Can a company set it? |
|---|---|---|
| Units | `default_units` | yes, `DefaultUnits` |
| Projection of new drawings | `default_projection` | no |
| Drawing templates | `part_drawing_template`, `assembly_drawing_template` | no |
| Weld symbols | `weld_symbol_standard` | no |
| Tolerances, number style | none | no |

The preferences are in [`design.rs:23`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/prefs/fields/design.rs#L23), the settings a company can lock in [`policy.rs:118`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/policy.rs#L118).

**A small bug on the way:** the weld preference asks whether the company locked it ([`design.rs:392`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/prefs/design.rs#L392)), but no such lock exists. It looks lockable and isn't.

### How you imagine it working

- **One preference, "Standard for new designs":** Automatic (default), ISO, ASME, or an entry from the library. It sits with the default units.
- **It is read once, when a design is made.** If it is Automatic, nothing is saved. Otherwise the new design gets the choice. The program never applies it to a design that exists, or to a file from someone else.
- **The weld preference stays** as the finer choice between ISO system A and B.
- **Settings profiles and company policy get the same value**, and projection, templates and weld symbols with it. A policy can recommend a value or fix it, as it can for units.
- A fixed value is shown with the reason ("set by your company"). It limits what new designs start with. It doesn't refuse to open an ASME file in an ISO company.
- **Scripts get it too, if they ask.** `file.new` gets an optional `standard`. Without it, a script gives the same result on every computer.

**Saved in the design:** only the design's standard, see the issue for that. The preference is saved like the other preferences.

### How to check

- [ ] Preference at Automatic: a new design saves as before.
- [ ] Preference at ASME: a new millimetre design has ASME as its chosen standard and stays in millimetres.
- [ ] Changing the preference changes no open or saved design.
- [ ] A policy that fixes projection, templates, weld symbols or the standard greys the row out and the value can't be changed. A test covers every name that Preferences asks for, so a lock can't be missing again.
- [ ] A settings profile carries the values to another computer.

### Depends on

The issue for one standard per design. The missing weld lock and the locks for projection and templates can be done now.

### Related

Part of the "Standards" collecting issue. #10260 and #32279 (company policy), #10648 (what a settings profile carries), #10523 and #21830 (templates for new designs), #4818 (first start).

Checked by reading `main` at `47d91ba1d8`.
