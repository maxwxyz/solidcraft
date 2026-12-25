**Quality reports and model comparisons: the records are public, and we could at least say that a report is there**

The concept above leaves shape quality findings for later, because the forum has no practice for them. That part is still right. But the records can be read by anyone. They are in the free schema, and they are the largest group in it: **358 of the 2407 record types of Edition 4**. Edition 1 has 180 of them.

### What such a file says

| Question | Example of a finding | Since |
|---|---|---|
| Is the shape clean? | `free_edge`, `gap_between_edge_and_base_surface`, `self_intersecting_surface`, `small_area_face` | Edition 1 |
| Are two models the same? | `different_volume`, `missing_face`, `mismatch_of_component` | Edition 2 |
| Is the triangle mesh clean? | `gap_in_triangulated_face`, `sharp_triangle_vertex` | Edition 4 |
| Do the tolerances make sense? | `semantic_pmi_without_presentation`, `insufficiently_constrained_datum_system` | Edition 4 |

All of them are built the same way: a criterion with a limit, a result, and a yes or no in `judgement`. The result can point to the faces or edges it is about, and the file can name the program that checked it.

I added a failed `free_edge` result to a file with a box and read it with `main` at `47d91ba1d8`. The box comes in and the report is dropped without a message.

### What a user should see

A supplier checks a part, gets two findings and sends the file with the report. After the import:

> The file has a quality report from another program: 14 checks, 2 not passed. Free edge: 3 edges. Small face: 1 face.

- The text says **who** stated it. It is the claim of the file, not a check by SolidCraft.
- A click on a finding selects the faces or edges, if the file links them.
- If the shape was changed after the import, the report is marked as out of date.
- An own check of a body belongs to #39289. The two lists should look the same, but never be mixed.

### Acceptance tests

- [ ] A cube with one open face and a `free_edge` result with three edges and `judgement` false gives one finding with three edges.
- [ ] The same result with `judgement` true is counted as passed and not listed as a finding.
- [ ] A result of a kind that SolidCraft doesn't know is counted with its record name.
- [ ] A comparison report names both files or parts, or says that the second one isn't known.
- [ ] A report with 100,000 results gives counts and the first 100 findings.
- [ ] Volume, area and centre still come from the check values. A quality report doesn't replace them.

### Small PRs, in this order

1. Name the report: how many criteria, how many passed and not passed. Part of the message in #39233.
2. Resolve faces and edges for the common shape findings.
3. The same for triangle meshes and tolerances.

Writing such reports isn't proposed. No public practice says how, and no program states that it reads them.

**Question for the maintainers**

Is step 1 enough for now? I recommend yes. It takes away the silence. Steps 2 and 3 are worth it once someone has a real file.
