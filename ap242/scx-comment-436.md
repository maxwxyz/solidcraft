**Where the remaining areas of AP242 belong**

I went through all record types of the four free schemas and matched them with the sub-issues here. Areas without a sub-issue, and where I would put them:

| Area | Where |
|---|---|
| Records no reader uses, handed over and written back | {{scx-new-unused-records}} |
| Usage records that give a wrong tree (bug) | {{scx-new-usage-kinds}} |
| Solids by construction: primitives, swept solids, Boolean trees | {{scx-new-constructed-solids}} |
| Point clouds, groups of the report | [427](https://github.com/tangency-labs/scx/issues/427), see the comment there |
| Curved triangles, hybrid solids | noted at [419](https://github.com/tangency-labs/scx/issues/419), no issue until a file exists |
| Areas with a special rule for plies | [435](https://github.com/tangency-labs/scx/issues/435), one more step after plies |
| Colour of a single placement, hidden state on export, second layer | no sub-issue. Small, next to the style code. SolidCraft needs it first: {{new-step-appearance}} |
| Folded and flat state of a part | reading is there. Writing two states of one part would be new: {{new-step-part-states}} |
| Quality reports, requirements, risks, tasks, rights, configurations | only names in the report. They need no geometry, so SolidCraft can take the records |
| Assembly constraints, mechanisms, harness, additive setup | SolidCraft, as decided. Names in the report |

**In numbers.** Edition 4 has 2407 record types. The reader knows about 250 of them by name on the landed state and about 475 with the open pull requests. For writing it is about 165 and 250. This counts names in the code and not quality. The rest is mostly data that scx should name and hand over, not model.

**One open point from decision 6.** The general way to carry extra data has no issue yet. The proposal for unused STEP records is separate from it, because those records are already in a form that can be written. If both should share a form, please say so before the second pull request there.
