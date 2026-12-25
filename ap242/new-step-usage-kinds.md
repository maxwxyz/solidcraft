STEP import: an extra part, a lost assembly or a lost position with some assembly records

### What happened

Three kinds of assembly records give a wrong model. In two of the three cases there is no message.

I wrote small STEP files by hand and read them with SolidCraft's own reader (`step_import`) on `main` at [`47d91ba1d8`](https://github.com/tangency-labs/solidcraft/commit/47d91ba1d84e0b78e2f288ce1e6621805e85f92a), Linux. Each file has a 10 × 20 × 5 mm plate or screw. An ordinary assembly with two placed plates comes in right.

| File | Expected | Result | Message |
|---|---|---|---|
| Top > Sub (100 mm up) > Plate (50 mm to the side). One more record names this plate from the top: `SPECIFIED_HIGHER_USAGE_OCCURRENCE` | 1 plate | **2 plates**, the second one at the origin | none |
| 4 screws as one usage with a quantity, placed at x = 50 mm: `QUANTIFIED_ASSEMBLY_COMPONENT_USAGE` | an assembly with the screw at 50 mm, count 4 | **1 screw at the origin**. No assembly, no count | none |
| An assembly with a document attached to its top part: `PRODUCT_DEFINITION_WITH_ASSOCIATED_DOCUMENTS`. Two plates at 0 and 50 mm | 2 plates in an assembly | **1 plate at the origin** in a node named "Import" | "1 product definition(s) are not reachable from any top-level product" |

So the mass, the parts list and the position are wrong. A user who doesn't count the parts won't see it.

### Why

In [`step_in/mod.rs`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/kernel-solidcore/src/step_in/mod.rs#L640):

- Line 640 reads `SPECIFIED_HIGHER_USAGE_OCCURRENCE` like a normal placement. The record only gives a name to a placement deeper in the tree. It never adds a part.
- A usage with a quantity is written as one record of several types. The reader compares single names, so it doesn't see the usage in it.
- Line 2660 takes only `PRODUCT_DEFINITION` as a top part. The kind with documents is a subtype with the same first four attributes.

All three have been in the schema since Edition 1. The [PDM Schema practice 4.3](https://www.mbx-if.org/home/wp-content/uploads/2024/05/pdmug_release4_3.pdf) shows how to use them (4.1.2 for quantities, 4.2.1.1 for the deeper placement).

### What should happen

1. A record that names a deeper placement adds no part. If it carries its own colour or its own position, the message says that this isn't used.
2. A usage with a quantity is a placement like any other. Without a position it becomes one part. The quantity is named: "4 pieces are stated, 1 is placed". Showing it in the parts list belongs to #36635.
3. A top part with documents is a normal top part.

### Acceptance tests

- [ ] The first file gives one plate, at (50, 0, 100) mm.
- [ ] The second file gives an assembly with one screw at x = 50 mm, and a message with the stated quantity 4.
- [ ] The third file gives an assembly with two plates at 0 and 50 mm and no message.
- [ ] A car with two equal axles of two wheels each, where all four wheels have such a deeper name, has four wheels.
- [ ] An ordinary assembly gives the same result as before.

### Small PR

One pull request for the reader, three regression tests in the existing file for STEP assemblies. No saved format, no new setting. Existing designs keep what they imported. **Update Link** on such a file will change the number of parts, and the reply should say so.

### Related work

#13736 (index), #36635 (assemblies), #39233 (message about unused records). The kernel scx reads the third file right and has the other two faults as well: {{scx-new-usage-kinds}}. Both readers should get the same three tests.
