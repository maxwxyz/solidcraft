## Design proposal: several faces or holes as one target, saved once

This is the design for tolerances and datums that belong to more than one face, for review before any code. It shares its saved form with the [proposal for a single hole in #36549](https://github.com/tangency-labs/solidcraft/issues/36549#issuecomment-8027124568), so that the file format changes only once. Stacked frames and linked tolerance zones are covered as far as public sources go.

### The problem

A tolerance or datum on the model can hold one face or one edge. Real parts need more:

- **Four holes, one position tolerance.** A `4×` diameter saves the number 4, but not which holes are meant.
- **One hole in two halves.** I put datum A on a hole and then cut a slot through it. The datum is lost: "face `F2:bore:side:0` is not found as one face".
- **STEP import.** In the public NIST files 235 of 362 tolerances point to a group of faces and are refused. With this proposal and #36549, 190 could come in complete, compared with 23 today (table in #36561).

There is also a trap for every list of holes. I made a 2 × 2 pattern of ⌀6 holes, put one datum on each wall, and then changed the pattern:

| Change to the pattern | Datum C, first on the hole at (32, 8) | `annotation.check` |
|---|---|---|
| skip the hole at (32, 8) | lost, the other three stay | reports it |
| 3 instead of 2 holes in the first direction | (20, 8), the same grid place with the new spacing | nothing to report |
| 3 instead of 2 holes in the **second** direction | **jumps to the hole at (8, 22)** | **no finding** |

The copies are numbered in order (`@F3.1`, `@F3.2`, …), and a longer second direction shifts the numbers. A chamfer on the rim of one copy jumps in the same way, so this is not only about tolerances.

Checked with SolidCraft 0.71.0 on macOS 27.3.

### Proposed behaviour

**The holes or faces are saved once as a group. Tolerances, datums and sizes point to it.** A single hole is a group with one member.

```text
Feature      4 holes on Plate                 (sketch, not a screenshot)
               1   ⌀6 at 8, 8
               2   ⌀6 at 8, 22
               3   ⌀6 at 32, 8
               4   ⌀6 at 32, 22               not found
             Controls the axis of each hole.
Type         Position
```

- **Two halves of one hole** are one member. The app sees that both faces lie on exactly the same cylinder.
- **Two holes** are two members, and only when the user picks both. "Add like holes" lists candidates. Nothing is added without a click.
- **Several flat faces** in one plane are one member. Faces in different planes are separate members.
- A tolerance on a group applies to every member. A datum on a group means all members together.
- Position, size and datum on the same holes share the group. Correcting a member once corrects all three.

| What changes in the model | What happens |
|---|---|
| A member is deleted or suppressed | It stays in the list as "not found". The tolerance needs attention and says "3 of 4 found" |
| A slot cuts a hole into pieces | Still one member, because all pieces lie on the same cylinder. If less than half of the circle is left, a tolerance on the axis needs attention |
| The pattern makes more holes | The tolerance keeps its four. `annotation.check` says "Pattern makes 6 holes, this covers 4" and offers to add them |
| The last tolerance of a group is deleted | The group goes with it |

### Saved format and older files

`annotations` gets a list `groups`. `controls` gets one new kind, `group`:

```json
"groups": [
  {
    "id": 12,
    "component": 0,
    "members": [
      { "id": 1, "faces": [ { "body": "Plate", "name": "F2:bore:side:0", "origin_feature": 1 } ] },
      { "id": 2, "faces": [ { "body": "Plate", "name": "F2:bore:side:0@F3.1", "origin_feature": 1 } ] }
    ],
    "size": { "plane": 4, "dimension": "k1" }
  }
],
"planes": [ { "id": 4, "frames": [ {
  "id": 7,
  "controls": { "group": { "id": 12, "of": "axis", "at": [11, 8, 6] } }
} ] } ]
```

| Field | Meaning |
|---|---|
| `members[].id` | Stays the same when members are added, removed or sorted. #36555 needs this |
| `faces` | All faces of one member, in the form used today |
| `size` | Optional. The diameter or width that belongs to the group, so that `4×` is counted and no longer typed |
| `of` | `surface` or `axis`. `middle_plane` for slots can follow without a new form |
| `at` | Where the leader touches |

Two optional fields on a frame belong to the same format change:

- `zones`: `separate` or `combined`, saved only when the user chose it.
- `composite_of`: the id of the frame above, for the rows of a composite tolerance. Every row stays a frame with its own id. Two independent rows have no such field.

**Older designs** open unchanged. A tolerance on one surface is still saved as `face`, so a design without groups stays readable in older versions.

**An older SolidCraft** opening a design with groups: I added such a list by hand and opened it with 0.71.0. It warns "Not read: section `annotations` (unknown field `groups`). Saving keeps it." The part opens, and none of its model annotations are shown there. This is the same cost as for a single hole in #36549. To pay it only once, the first pull request already reads the whole form and lists what it can't edit yet.

### STEP export and import

The public [CAx-IF PMI practice 4.1](https://www.mbx-if.org/home/wp-content/uploads/2024/06/rec_pracs_pmi_v41.pdf) has a place for each case:

| In SolidCraft | In the STEP file | Section |
|---|---|---|
| one member, several faces | one `SHAPE_ASPECT` with a set of faces (`ITEM_IDENTIFIED_REPRESENTATION_USAGE`) | 6.1, 6.5.1 |
| several members | `COMPOSITE_GROUP_SHAPE_ASPECT`, "pattern of features" | 6.4.1 |
| one surface cut by a slot, on import | `COMPOSITE_GROUP_SHAPE_ASPECT`, "multiple elements" | 6.4 |
| datum on all members together | `DATUM_FEATURE` related to each member | 6.5.2 |
| `composite_of` | `GEOMETRIC_TOLERANCE_RELATIONSHIP` named "composite" | 6.9.9 |
| `zones: combined` in an ISO design | modifier `COMMON_ZONE` | 6.9.3 |

- For "multiple elements" the text names one attribute and the example uses another, so the reader accepts both.
- A datum that applies to each hole **individually** is a different case in 6.5.2. It stays in the list of items not read.
- A tolerance with a missing member is not written, and the reply says why. Writing it for three of four holes would change the requirement.

### Commands and schemas

| Command | Change |
|---|---|
| `annotation.group.add`, `.edit`, `.list` (new) | Members as lists of picks, with `dry_run`. The reply gives each member's state |
| `annotation.group.suggest` (new, read-only) | Like holes and bosses on the same body, found on exact geometry |
| `annotation.frame.add`, `.edit`, `annotation.datum.add`, `.edit` | `controls` also takes `{"group": 12}` or a list of picks |
| `annotation.list`, `.check` | Show the group, its members and which are missing |

A group is limited to 1,000 members with 64 faces each.

### What stays open until it is checked against the standards

- What a tolerance on several features means when neither "separate" nor "combined" is stated, for ISO, ASME and JIS. Until then the app shows and saves what the user chose and makes no claim.
- Composite rows are offered in ASME designs only. The CAx-IF practice limits the relationship to ASME. A composite frame is never turned into another kind.
- "All around", "between A and B" and restricted areas need a boundary on the surface as well as members. They get their own proposal.

### Alternatives I would not use

| Alternative | Why not |
|---|---|
| A member list inside every tolerance | Position, size and datum of the same four holes would hold three lists that can differ |
| Saving "all copies of the pattern" | A new hole would silently get a tolerance nobody decided on |
| The existing named selections | They have names but no ids, and skip missing items without a word |
| Several rows inside one frame | A row could not be checked, measured or exported on its own |

### Tests

- [ ] Four holes with one position tolerance: export, import and export again keep four members. Swapping two holes makes the test fail even though all counts are equal.
- [ ] Skip one hole: three are found, one is listed, nothing is exported for the tolerance. Bringing it back clears the finding.
- [ ] Add a hole in either pattern direction: every member stays on its hole.
- [ ] A hole cut by a slot stays one member with one axis. Two holes on the same axis stay two members.
- [ ] Two pads as one datum survive saving, reopening and STEP.
- [ ] Two independent rows are written without a relationship.
- [ ] A design without groups is saved exactly as before.

### Pull requests

1. The saved form and the axis of a single hole (#36549).
2. Copies of a pattern keep their names when the count changes, as #13158 did for the names of bodies.
3. Groups with several members in the commands, the check and the window.
4. STEP export and import of groups, together with #36561.
5. `zones` and `composite_of`, once their meaning is checked against the standards.

### Questions for the maintainers

1. **Should the members be saved once as a group that tolerances, datums and sizes share?** I recommend yes.
2. **Should new holes of a pattern join a tolerance by themselves?** I recommend no, with a finding that offers to add them.
3. **May the names of pattern copies be fixed first, for every reference and not only for annotations?** I recommend yes. Chamfers have the same problem, and a list of members is only as good as these names.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

