STEP: read and write a part in several states, such as folded and flat

### What are you trying to do

I send a bent sheet metal part to a shop. They need the bent shape for checking and the flat shape for cutting. Today these are two files that nothing connects. If I get one STEP file with both, SolidCraft shows two parts.

The same goes for a casting before and after machining, and for an assembly with an exploded view.

### What the file format offers

The free practice [Alternative Shapes 1.0](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_alt_shapes_v1.pdf) describes four cases. #36644 covers the first and says that the second needs its own proposal. This is that proposal.

| Case | Example | Chapter | Here |
|---|---|---|---|
| Same shape in another form | exact body and a coarse mesh | 5 | #36644 |
| Same part in another state | folded and flat, cast and machined | 6 | **yes** |
| Another shape of one placed part | a seal pressed into its groove | 7, not tested yet by the forum | name it |
| Another view of an assembly | assembled and exploded | 8, not tested yet by the forum | later step |

In a STEP file both states belong to the same part number and revision. The second state has its own view with the mark `alternative shape representation`. If the two are steps of making the part, a relation says which comes first. For sheet metal that is the flat one, because the shop cuts first and bends then.

**What happens today.** I wrote a file with a folded and a flat shape of one part number, following chapter 6 of the practice, and read it with `main` at `47d91ba1d8`. It gives two bodies, "Folded" and "Flat", in two parts with the same name and number. So the parts list has two parts and the mass is counted twice. There is no message.

### How you imagine it working

**Import**

1. The main state comes in as the part. The other states are listed: part, name of the state, order.
2. A part with two states counts once in the parts list and once in the mass.
3. **Insert the other state** is a choice in the import, for people who need the flat shape. It comes in as its own hidden body.

**Export**

| `file.export_step {states}` | Writes |
|---|---|
| left out (default) | only the shape as today |
| `["flat"]` | the folded part and the flat pattern as its second state |

- The flat pattern is the one `sheet.flat_pattern` makes. If it can't be made, the export says why and writes the folded shape only.
- Bend lines go along as curves on the flat shape if SolidCraft can write curves by then (#36644). Otherwise the reply says that they are missing.
- The reply lists the states it wrote.

**Exploded views** (step 4 below) use the same structure with other placements. SolidCraft already has them (`explode.create`).

### Limits

- Nothing links a face of the flat shape to a face of the folded shape. The practice has no rule for that.
- SolidCraft doesn't rebuild bends from an imported pair.
- A configuration with another length is another part or another variant, not a state. That belongs to #36635.

### Acceptance tests

- [ ] A file with a folded and a flat shape of one part number gives one part, one row in the parts list and the mass of one part. The other state is named.
- [ ] The same file with the order of the two records swapped gives the same result.
- [ ] A 100 × 60 × 2 mm sheet with one 90° bend goes out with `states: ["flat"]`. Read again, both shapes have the same volume as before.
- [ ] Two different parts without such a mark still come in as two parts.
- [ ] An export without the option is byte for byte the same as before.

### Small PRs, in this order

1. Import: recognise states, take the main one, name the others. No new saved data.
2. Import option to bring another state in.
3. Export of the flat pattern as a second state. First PR with a new parameter, for design review.
4. Exploded view as a second view of an assembly.

**Questions for the maintainers**

1. **If a file has no mark that says which state is the main one, which comes in?** I recommend the one named in the assembly. If there is no assembly, take the first and say so.
2. **Should the flat pattern go along by default for sheet metal parts?** I recommend no. Many programs would show two parts, as SolidCraft does today.

### Related work

#13736 (index), #36644 (two forms of the same shape), #26406 (plugins that write a flat pattern as its own file), #36635 (variants).
