Hand over the STEP records an import did not use, so a caller can keep them and write them back

A customer sends a part with requirements and a ply table. SolidCraft changes the colour and sends it back. The requirements are gone, although nobody touched them. [SolidCraft 39239](https://github.com/tangency-labs/solidcraft/issues/39239) wants to keep such data and write it out again. For that the kernel has to give the records away on reading and take them back on writing.

[427](https://github.com/tangency-labs/scx/issues/427) left this as its open question: "worth its own issue once step 1 shows how much there is". Step 1 has landed, so the import already knows which kinds were not used.

## What is there today

Checked at `3e3dc89396` and on the landed branches.

- The caller owns the parsed `Exchange`, and `parse(write(x)) == x` holds for a whole file. So the raw records can be written.
- The import report names unused kinds with a count and the first id. It gives no records.
- `write` takes no foreign records.
- Names that end in `_relationship`, `_assignment`, `_association`, `_role`, `_context`, `_unit` or `_representation_item`, and a list of about 300 known names, are never reported. Among them are records with a meaning of their own, for example `REQUIREMENT_ASSIGNMENT`, `MATED_PART_RELATIONSHIP` and `PRODUCT_MATERIAL_COMPOSITION_RELATIONSHIP`. Outside helper areas such as units, about 350 names of the schema have such an ending and are in no group.

## Proposed

**1. Name what the report leaves out today.** Replace the rule on name endings by a list of helper records, checked against the names of the schema.

**2. Reading: nets with anchors.** A function gives the unused records as separate nets. A net is a root record with everything it needs. It ends at an **anchor**, which is a record the import did use: product, body, face, edge, placement, tolerance. Each anchor is given as the item the caller already knows (`FileItem`).

```mermaid
flowchart LR
  E["Exchange"] --> I["import"]
  I --> B["bodies, parts, PMI"]
  I --> U["nets of unused records"]
  U --> A["anchors: body 1, face 12"]
  B --> W["write"]
  U -->|"caller keeps or drops"| W
```

**3. Writing: take nets back.** `write` accepts nets together with the new item for each anchor. It gives the records new numbers, joins shared records and returns the list of what was written and what was left out. A net with a missing anchor is left out as a whole.

**4. The edition.** A net states the lowest edition that has all its records. This follows [decision 3](https://github.com/tangency-labs/scx/issues/436#issuecomment-8047453668): the lowest edition that holds the data, or left out with a warning when the caller named a lower one.

scx doesn't interpret the content of a net, and the result says so.

## Checks

| Case | Expected |
|---|---|
| A box with one requirement on one face | one net, one anchor of kind face |
| The net written with the same box | read again: the same net, the same face, equal attribute values |
| Two requirements that share a person | two nets, the person is written once |
| The anchor of one net is missing on writing | this net is left out and listed, the other is written |
| A net of an Edition 4 record, Edition 1 named | left out and listed |
| A record that points to itself, and a loop of 1000 records | ends, one net |
| A file with 1,000,000 unused records | a limit on records and bytes, and the total number |
| A file that scx wrote | no nets |

## Limits

- No signatures, no check values. The caller decides about approvals and security classes.
- No merging of two files with nets for the same part.
- This is not the general way to carry extra data from decision 6. That one is for data that doesn't come from STEP, such as display meshes. If both can share a form, that should be decided there first.

## Pull requests

1. The list of helper records instead of name endings.
2. Reading nets.
3. Writing nets back.

The first can start now. The second needs nothing that is open. The third touches the writer, so it should come after the edition work, which has landed.

## Open question

Should a net carry `Exchange` records or a type of its own? I recommend `Exchange` with a table of anchors. It needs no new model, and the writer already knows the form.

## Related

Tracker [436](https://github.com/tangency-labs/scx/issues/436), [427](https://github.com/tangency-labs/scx/issues/427), SolidCraft [39239](https://github.com/tangency-labs/solidcraft/issues/39239), [39233](https://github.com/tangency-labs/solidcraft/issues/39233).
