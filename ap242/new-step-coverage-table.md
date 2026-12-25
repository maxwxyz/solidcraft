STEP: a coverage table that a test checks against the free AP242 schemas

### What are you trying to do

Someone asks whether SolidCraft supports STEP AP242. Today the honest answer is a table in a comment on #13736. It was right on the day it was written. Since then triangle shapes, the edition choice and several messages have changed, and nobody notices when a row is out of date.

I want to look up any kind of STEP data and see what SolidCraft does with it. And I want a pull request that changes this to change the table too.

### How you imagine it working

**1. One list, checked by a test.** A text file in the repository has one line for each record type of the schema, 2417 over the four editions:

| Record type | Area | Editions | State |
|---|---|---|---|
| `advanced_face` | exact shape | 1 to 4 | used |
| `cubic_bezier_triangulated_face` | curved triangles | 2 to 4 | named |
| `cartesian_point` | helper | 1 to 4 | helper |
| `risk_level` | risk | 4 | named |

There are five states:

| State | Meaning |
|---|---|
| `used` | the reader turns it into something in the design |
| `kept` | stored with the part and written back unchanged (#39239) |
| `named` | the import message lists it with a count (#39233) |
| `helper` | never listed alone, because it only serves another record |
| `silent` | lost without a message. The number of these lines may only go down |

A first version of this list exists: `entities.tsv` with record, first and last edition, and area. It names no code, only the public record names.

**2. The test.** It compares the list with the names the reader and writer know, and with the group table of the import message. It fails when a record is missing in the list, when a line says `used` and no code knows the name, and when `silent` grows. This is the same idea as the lists in `xtask/mesh-decisions/`, which only shrink.

**3. A page for people.** From the list and a short second table, one page is generated. It has one row per capability and answers: read, shown, written, survives a round trip, for which edition, in a STEP text file or in XML. The rows follow the [public coverage tables of the forum](https://www.mbx-if.org/home/cax/implementation-coverage/), so users can compare. A cell says `yes` only if an automatic test is named next to it.

**4. A check of the files we write.** For each edition, a test takes our own exported files and checks that every record exists in that edition and has the right number of attributes. That catches a record of Edition 4 in a file that says Edition 1.

```mermaid
flowchart LR
  S["schema, 4 editions"] -->|script, by hand| L["list in the repo"]
  L --> T{"test"}
  C["names in reader and writer"] --> T
  M["groups of the import message"] --> T
  T -->|differs| F["test fails and names the line"]
  L --> P["page for users"]
```

**What this is not.** It is no claim that SolidCraft conforms to the standard. I found no public list of conformance classes for AP242, so nobody outside could check such a claim. It is also no goal to read all 2407 records of Edition 4. `named` is a fine state for a risk assessment.

### Acceptance tests

- [ ] Every record type of Editions 1 to 4 has exactly one line.
- [ ] Removing a name from the reader without changing the list fails the test, and the message names the record.
- [ ] A new record type in the reader without a change in the list fails the test.
- [ ] A made-up file with one record of each `named` type gives a message for each group, and no `silent` type.
- [ ] A file exported as Edition 1, 3 and 4 contains no record that the edition doesn't have. A test file with one wrong record fails.
- [ ] The test needs no network and no schema file in the repository.

### Small PRs, in this order

1. The list with the area of each record and the test against the reader. It can start now.
2. The link to the group table of #39233, once #40678 has landed.
3. The check of written files.
4. The generated page, and a link to it from #13736 instead of the table by hand.

The kernel scx has its own reader and its own list of unused kinds. The list should get a column for it before SolidCraft moves to scx.

### Related work

#13736 is the index. #39233 names unused records on import, #39234 what an export leaves out, #39239 keeps records. #2664 found that few tests notice a changed STEP reader.

**Questions for the maintainers**

1. May the list of record names be in the repository? It has names only, no text of the standard. I would generate it with a script that takes the schema file as an argument, and not commit the schema.
2. Is `xtask` the right place for the test? I recommend it, because the check is about source and lists, like `cargo xtask mesh-decisions`.
