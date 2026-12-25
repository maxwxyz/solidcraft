**What STEP can and can't carry for welds and bonds**

I checked the free AP242 schemas for the STEP part of this issue. **A STEP text file has no record for a weld.** This supports what RFC 0025, section 8.5, says: welds go out as bodies, and later as drawn symbols.

| Form | What it has for joints between parts |
|---|---|
| STEP text file, Editions 1 to 4 | four general records: `component_feature_joint`, `assembly_joint`, `connection_zone_based_assembly_joint`, `assembly_bond_definition`. They say that two parts are joined there. No weld type, no size |
| Symbols as text | the [practice for PMI as text](https://www.mbx-if.org/home/wp-content/uploads/2024/05/rec_prac_unicode_strings_v1_20230425.pdf) has signs for weld symbols (chapter 8). The text can stand in a note or a drawn callout |
| AP242 as XML | a list of joined parts with a type: `welding`, `spot_welding`, `laser_welding`, `friction_welding`, `brazing`, `gluing`, `riveting`, `bolted_joint` and more. No field for the size of a weld. The PDM forum has a [use case for joined parts](https://www.mbx-if.org/home/wp-content/uploads/2026/08/PDM-IF_Use_case_Fasteners-V1.1.pdf), which points to a separate file for the details |

**So for a weld from `crates/doc`, in this order**

1. **Tell the user.** The beads go out as bodies, as today. The export reply adds that the weld data (type, size, process) isn't in the file (#39234).
2. **Drawn symbol**, as the RFC proposes, with a leader to the joint (#36564). New here: the practice has a text form for the same symbol. Written along with the drawing, a program can read it as text.
3. **A joint record** between the two parts, named like the weld, so the other side can see which parts belong together. It carries no size. Only if someone asks for it.
4. **XML** only after the reader for it exists (#39705) and someone has a file to test with.

The weld data in the design should stay complete, whatever STEP can hold. Nothing in it needs to be left out because of STEP.

**Import.** Name the four records with a count: "2 joints between parts, not used" (#39233).

**Acceptance tests**

- [ ] A design with two welds: the beads are in the file as bodies, and the reply names the data of two welds as left out.
- [ ] With drawn annotations on, each weld has one callout with its symbol text, linked to the faces of both parts.
- [ ] A file with one `assembly_joint` names one joint on import.

I know this issue only by its title and the RFC. If its text already covers one of these steps, that comes first.
