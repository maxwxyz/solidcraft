**What full AP242 support would mean, and what our issues still don't cover**

I compared the free schemas of all four editions, record by record, with the issues, the pull requests and the source at [`47d91ba1d8`](https://github.com/tangency-labs/solidcraft/commit/47d91ba1d84e0b78e2f288ce1e6621805e85f92a). The planned work covers the well-known part of the standard. Some areas had no issue at all.

### In numbers

| | Edition 1 | Edition 2 | Edition 3 | Edition 4 |
|---|---|---|---|---|
| Record types in the schema | 1726 | 2122 | 2140 | 2407 |
| in areas an issue covers fully | 29 % | 27 % | 27 % | 24 % |
| in part | 54 % | 57 % | 57 % | 58 % |
| not at all | 17 % | 17 % | 17 % | 18 % |
| Known by name to our reader | 180 | 182 | 182 | 181 |

By area it is 23 of 59 fully, 28 in part and 8 not at all. This was the state before the texts below. The shares count records, not importance. 358 of the 2407 records only describe quality reports on shapes, while a complete bracket with holes needs a few dozen.

The attributes of a record have the same order in all four editions, so one reader fits all of them. New editions add records and words.

### Three levels instead of "100 %"

| Level | For the user | For AP242 |
|---|---|---|
| **1. Nothing is lost silently** | Every kind of data is used or named in a message | possible for all 2407 records, and the first goal |
| **2. Nothing is destroyed** | What SolidCraft can't use goes back out unchanged, as long as the part wasn't changed | #39239 |
| **3. It can be used** | See it, edit it, write it | where a CAD user needs it |

Level 3 for all records would be complete only on paper. SolidCraft doesn't need a dialog for risk levels or person types to keep them safe. I also found no public list of conformance classes for any edition. So a claim should always name the capability, the edition and the kind of file, for example "reads flatness as data, Editions 1 to 4, STEP text file".

### Areas that had no issue

| What users send | Where it is now |
|---|---|
| A part in two states, folded and flat, cast and machined | {{new-step-part-states}} |
| Solids given as blocks, Boolean trees, swept disks | {{new-step-constructed-solids}} |
| Colour of one placed part, hidden bodies on export, order of styles | {{new-step-appearance}} |
| Security class, export licence, usage rights, signatures | {{new-step-handling-notices}} |
| One verdict on whether a file is fit for an archive | {{new-step-archive-check}} |
| A table that a test keeps true | {{new-step-coverage-table}} |
| **Bug:** an extra part, a lost assembly or a lost position with some assembly records | {{new-step-usage-kinds}} |

The rest went as comments to existing issues, among them variants, spare parts and quantities #36635, quality reports on shapes #36633, curves and scans #36644, mates and motion states #36636, limits for composite plies #36640, tasks and work orders #36642.

### Changed since the table of 24 December

I corrected the rows in that comment. Triangle bodies now come in with their exact shape counted once, the edition can be chosen, free curves are counted in a message, and compressed files and XML have open pull requests (#39704, #39705).

### Order I suggest

```mermaid
flowchart LR
  A["Name what is not used<br/>39233, 39234"] --> B["Coverage table<br/>with a test"]
  A --> C["Finish PMI, IDs, check values<br/>36561, 36562, 36632, 36633"]
  C --> D["Packages and XML<br/>36646, 36635"]
  D --> E["Joints, harness, variants<br/>36636, 36639, 36635"]
  C --> F["States, callouts, views<br/>36644, 36564"]
  B --> G["Keep and write back<br/>39239"]
  G --> H["Composites, holes, tasks<br/>36640, 36642"]
```

1. #39233 with a plain word for every area. This alone gives level 1 on import.
2. Fixes that need no design: wrong assemblies ({{new-step-usage-kinds}}), overriding styles and hidden bodies on export ({{new-step-appearance}}).
3. The coverage table, so that this comment doesn't get old.
4. PMI, IDs and check values as planned.
5. The rest as in the picture.

**Questions for the maintainers**

1. Is level 1 for all editions a fair meaning of "full AP242 support" for SolidCraft? I recommend yes, with level 2 as the second milestone.
2. The kernel scx will replace the STEP reader here. Should new geometry kinds such as Boolean trees go only into scx? I recommend yes. Messages, XML files and everything about the design stay here.
