STEP export: check whether a file is fit for a long-term archive and give a report

### What are you trying to do

Aircraft, rail and machine makers must keep models for decades and prove later that the shape is still the one that was released. I export STEP for that. Today I get a file, but no statement on whether it can be checked again in twenty years.

### What already exists, and what is missing

The parts of such a check are planned in several issues. No issue puts them together.

| Needed | Where |
|---|---|
| Volume, area and centre in the file, compared on reading | #36633 |
| Number of children and position check for assemblies | #36633 |
| Counts and check values for tolerances and views | #36562, #36564 |
| Number of attributes | #36637 |
| Edition named in the file | done in #38947 |
| List of what was left out | #39234 |
| Every record valid for the edition | coverage table (see below) |
| **One verdict with a report** | **this issue** |

The archive standard of the aircraft industry is [LOTAR](https://lotar-international.org/lotar-standard/) (EN/NAS 9300). It has parts for exact geometry, assemblies, drawn and semantic PMI, product structure and composites. The texts are paid, and I haven't read them. A free [LOTAR document on viewers](https://lotar-international.org/wp-content/uploads/2020/05/Requirements_LOTAR_3D-Visualization_v1.0_RELEASED.pdf) and the free practices name three levels: no check values, the required ones, and the required plus optional ones.

### How you imagine it working

SolidCraft already has `file.verify_export`. It answers whether a file was made from exactly this state of the design, with the help of a stamp. It doesn't look at the shape in the file. This proposal adds that part.

`file.check_step {path, against?: "design"}` opens a STEP file, changes nothing and returns a report. The export dialog has a button **Check after export** that calls the same command.

| Row of the report | Result |
|---|---|
| File can be read, edition known | yes, Edition 3 |
| Records valid for the edition | yes |
| Check values for 12 of 12 parts | 12 match |
| Check values for 3 of 3 assemblies | 3 match |
| Tolerances with check values | 0 of 14, not written |
| Left out of the file | 2 joints, 1 named view |
| Compared with the open design | same volume, centre and count |
| **Result** | **Shape and structure can be checked again. Tolerances can't.** |

- Each row says what was compared, the limit and the largest deviation.
- The report can be saved as text or JSON next to the STEP file, with the version of SolidCraft, the date and the hash of the file.
- The check reads the written file again. It never uses the design as proof that the file is right.
- The wording stays factual: "can be checked again", never "LOTAR compliant". Nobody can state that without the paid texts and an audit.

### Limits

- SolidCraft reading its own file can miss an error that writer and reader share. The report says that a second program is still needed. The free analyser of NIST does part of that.
- No archive package with metadata, no signatures, no storage.

### Acceptance tests

- [ ] An export with check values gives a report where shape and structure match.
- [ ] The same file with one placement moved by 1 mm by hand: the row for assemblies fails and names the parent.
- [ ] The same file with one face removed: the row for parts fails.
- [ ] A file without check values gives "no check values", never "match".
- [ ] A file that says Edition 1 and has a record of Edition 4 fails the row on records.
- [ ] The report of the same file is the same on Windows, macOS and Linux, apart from the date.

### Small PRs, in this order

1. `file.check_step` with the rows that exist today: readable, edition, volume, area, centre. It can start after the first PR of #36633.
2. Compare with the open design.
3. The row on valid records, after the coverage table.
4. Rows for assemblies, tolerances, attributes, as their check values land.
5. Button in the export dialog and saved report.

**Questions for the maintainers**

1. **A new command, or more rows in `file.verify_export`?** I recommend a new command. It also works for files from others, which have no stamp. Both can show their result in one window.
2. **Should a failed check delete the exported file?** I recommend no. The report is enough, and the user decides.

### Related work

#13736 (index), #36633 (check values), #36562 (edition and PMI), #39234 (what an export leaves out), #39289 (checks on a body in the design).
