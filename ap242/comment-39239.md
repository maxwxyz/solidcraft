**How to find out what belongs to a kept record, and what must not travel on**

Three points came up when I went through the schema for this issue.

### 1. A record is never alone

A requirement points to its version, a context, a person and a date. The face it applies to is reached through other records, often against the direction of the arrow. So "keep the record" means keep a small net.

```mermaid
flowchart LR
  R["requirement_assignment"] --> P["requirement, its version"]
  P --> C["context, language"]
  R --> S["shape aspect"]
  S --> L["link record"]
  L --> F["face 12 of the body"]
  classDef anchor fill:#d7f5e6,stroke:#16714b,color:#0c412d
  class F anchor
```

A rule that can be tested:

1. Start with an unused record that has a meaning of its own (a row in the table of #39233).
2. Take everything it points to, and everything that points to it, until you reach a record that SolidCraft writes itself: product, body, face, edge or placement. These are the **anchors**.
3. If all anchors are still there and unchanged, the net can be written. Otherwise it is left out **as a whole** and named. Half a requirement is worse than none.
4. Records that two nets share are written once.

### 2. The edition of the file

A net from an Edition 4 file can hold records that Edition 1 doesn't have. SolidCraft writes Edition 1 by default. So kept data may need a higher edition in the file name of the schema. The coverage table ({{new-step-coverage-table}}) knows the first edition of each record. If the user asked for a lower edition, the net is left out and named.

### 3. Never write these back

| Kind | Reason |
|---|---|
| Signatures | they belong to the old file |
| Check values | the shape is measured again (#36633) |
| Quality reports | a statement about the old file. Only if nothing changed, and even then the report should say which file it was made for |
| Approvals and release state | the export is a new file that nobody approved |
| Security class, usage rights | show them and warn (see {{new-step-handling-notices}}). Leave them out only with a message, never silently |

### Acceptance tests to add

- [ ] A requirement on a face, with its version, context and person: after a rename of the part and an export, all of them are there once and point to the same face.
- [ ] Two requirements that share a person give this person once.
- [ ] A net with 5 anchors, one of them changed: the whole net is left out and named.
- [ ] A net from an Edition 4 file, exported as Edition 1: left out and named, or the edition is raised, but never written into a file that says Edition 1.
- [ ] A net that contains itself ends without an endless loop.

The kernel scx has no way yet to hand over unused records. There is a text for that ({{scx-new-unused-records}}).
