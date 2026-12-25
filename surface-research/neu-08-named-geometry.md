Use a named selection of edges or faces as the input of a feature

### What are you trying to do

A rim consists of 14 edges. Fillet, Extend, Offset Curve and a cover part use it. I want to pick the rim once, call it "Top rim" and use the name everywhere. If the rim changes, I correct it in one place.

This also makes a design easier to read for others: the name says what the pick is for. A script or an agent can use the name instead of coordinates.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`named_selection.save`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/named_selection.rs#L31) stores bodies, faces, edges and features under a name. The names are saved in the design, can be updated, and can be written to STEP.
- They only select. A feature that is made from such a selection stores its own copy of the picks. Updating the named selection later doesn't change the feature.

### How you imagine it working

1. Pick edges, right-click, **Save Named Selection**, as today.
2. In a feature, the pick field accepts the named selection from the browser. It shows one row, "Top rim (14 edges)".
3. The feature keeps the link. Updating the named selection rebuilds every feature that uses it, in one undo step.
4. The row has **Unlink**, which turns it into normal picks.
5. The browser shows which features use a named selection.

Rules:

- A feature may only use geometry that exists at its place in the timeline. If the named selection holds something later, the feature says which item.
- Deleting a named selection that is in use turns the links into normal picks and says so. Nothing breaks.
- An empty or half-lost named selection gives a warning at the feature, with the number of lost items.

```json
{"command": "solid.chamfer", "params": {
  "edges": {"selection": "Top rim"}, "distance": 2}}
```

### How to check

A block of 40 × 30 × 20 mm. The named selection "Top rim" holds one top edge of 40 mm. A chamfer of 2 mm uses the name.

| Step | Volume |
|---|---:|
| block | 24,000 mm³ |
| chamfer on one edge, minus ½ · 2 · 2 · 40 | 23,920 mm³ |
| opposite top edge added to "Top rim" | 23,840 mm³ |
| undo | 23,920 mm³ |

- [ ] The volumes are right, and the feature itself was never edited.
- [ ] Renaming the selection changes nothing.
- [ ] Deleting it leaves 23,840 or 23,920 mm³, whichever was there, and the chamfer has normal picks.
- [ ] Save, reopen, rebuild: same volume, still linked.
- [ ] A design without links saves the same content as today.

### Decision needed first

The link is a new thing in the design file, so it needs one format entry, and older versions must refuse or ignore it in a defined way. I suggest to start with fields that take a list of edges or a list of faces of one body, and to leave out bodies, sketches and assemblies.

### Where the work goes

All in the app: file format, pick field, rebuild order and commands. The kernel is not involved.

### Related

NEW-04 replaces one input everywhere. With this issue, that is one update of a name for lists of edges and faces.
