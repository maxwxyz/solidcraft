# Choose one standard for a whole design, with a preview before anything changes

### What are you trying to do

I get an order that says "everything to ASME". Today I set the tolerances for each component, then each drawing, then the number profile of each drawing, then the welds. If I forget one, nobody tells me.

I want to choose the standard once for the design. Before it happens I want to see what changes, what can't change, and what stays as it is.

### How you imagine it working

**One saved choice per design.** Automatic, ISO or ASME, later a company's own. It fills in every area where nothing else was chosen. Strongest first:

1. one item, for example the decimals of one dimension
2. a component or a drawing
3. **the design (new)**
4. automatic, as today: units for the model, first sheet for a drawing

**Automatic stays the default** and saves nothing. Files without a choice read as they do today.

**A switch shows its effect first.** Draft, not a screenshot:

```text
+-- Standards ------------------------------------------------------- x -+
| Standard   [ ASME                                                  v ] |
|                                                                        |
| ISO to ASME: what happens                                              |
|                                                                        |
| [x] Tolerances, model    7 tolerances, 2 need attention        [Show]  |
|       Symmetry is not available in ASME Y14.5-2018                     |
| [x] Drawing 1            redrawn, no value changes                     |
| [ ] Welds                stay ISO 2553:2019 A                          |
|       W3 has no symbol in AWS A2.4:2020                        [Show]  |
| [x] First choice         inch fasteners and gauges first               |
|                                                                        |
| Not changed: units, language, paper, projection                        |
|                                              [ Cancel ]  [ Change ]    |
+------------------------------------------------------------------------+
```

- **Tolerance values are never converted.** The same symbol can mean something else. What the other standard doesn't have is kept and listed.
- **Welds** use the path that exists: `weld.standard` converts a fillet's throat to a leg for AWS, or refuses the switch and names the weld ([`weld.rs:860`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/cmd/weld.rs#L860)). If it refuses, the weld area can stay behind and the rest still switches.
- **An area that is unticked** keeps its present value as its own choice.
- **Units, language, paper and projection never change** with it.
- **Change is one undo step** for all areas together.
- A standard without support in an area says so: "not available, stays ISO 5817".

**Commands.** `document.standards` from the overview issue also takes `standard` (`automatic`, `iso`, `asme`), `keep` (areas that stay) and `dry_run`. The reply lists per area what changed, `needs_attention` and `refused`. Programmatic calls never open the window.

**Saved in the design.** One optional field, written only when chosen, in one new file `crates/doc/src/format/pending/design-standard.rs`:

```json
"design_standard": {
  "id": "asme", "revision": 1,
  "areas": {
    "model_tolerances": "asme_y14_5_2018",
    "drawing_tolerances": "asme_y14_5_2018",
    "drawing_numbers": { "id": "asme_y14_5", "version": 2 },
    "first_choice": "inch"
  }
}
```

`drawing_numbers` is shortened here, the design saves the whole profile. Editions are saved by name, so a later edition never changes an old file. Welds keep `weld_standard`, which is per design already.

**An older release** warns about the newer format and reads such a design by its units. A millimetre design set to ASME would show as ISO there. The format note has to say this.

### Questions for the maintainers

1. **Do you want a saved standard per design at all?** I recommend yes. A program setting would change files when they move to another computer, and templates act only once.
2. **Should an area that can't switch block the whole switch, or stay behind?** I recommend that it stays behind and is named. `weld.standard` refuses completely today, which is right for welds among themselves.

### How to check

- [ ] A design that never chose saves byte for byte as before.
- [ ] Automatic → ASME → Automatic gives the first file again if no area was unticked and no weld was converted.
- [ ] `dry_run` names the same items as the real switch and changes nothing.
- [ ] One undo brings back tolerances, drawings and welds together.
- [ ] A component or drawing with its own choice keeps it.
- [ ] Switching the units after a choice doesn't change the standard.
- [ ] An unknown standard from a newer version is shown by name, kept on save, and not read as ISO.
- [ ] The file opens the same on a computer with other preferences.

### Depends on

The overview issue. For the model part #39564 (back to automatic, `dry_run`). Better after the two drawing issues, so that a drawing has one rule to switch.

### Related

Part of the "Standards" collecting issue. #36548, #27003, #24180, #26314 (a design keeps a full copy of what it uses).

Checked by reading `main` at `47d91ba1d8`.
