**Test result: any shape accepts any surface tolerance today, and the check stays silent**

I tried 21 combinations on a plate with a hole in SolidCraft 0.71.0 (macOS 27.3). `annotation.frame.add` accepted all of them, and `annotation.check` had no finding for any. The choices only know "surface" or "size", not whether the pick is flat or round. The panel shows the same: for a bore's wall it offers the same list as for a flat face, starts on Flatness and greys out Position.

| Accepted today | Why it can't be right |
|---|---|
| Cylindricity or roundness on a flat face | there is no round feature |
| Flatness on a bore's wall, or on a diameter dimension | there is no flat feature |
| Flatness or cylindricity on a straight edge | the edge belongs to two faces, so it isn't clear which one is meant |
| Perpendicularity to a datum that is parallel to the face | the nominal angle is 0° |
| Parallelism to a datum that is square to the face, or to the face itself | the nominal angle is 90°, or the reference is the feature itself |
| Runout of a bore to one flat datum | there is no axis to turn around |
| ⌀ zone on an overall length | the zone would need an axis |
| Flatness 0.1 and 0.02 on the same face | one of the two is a mistake or has no effect |
| Ⓜ on a hole whose diameter has no tolerance | no maximum material size is given, unless a general tolerance covers it |

One message is also misleading: for a size dimension, roundness is refused with "form tolerances have no datum references". The actual reason is that roundness controls the surface.

**Suggested first PR, without new saved data or new controls**

This part doesn't have to wait for #36548 or #36549.

`annotation.choices` optionally takes the same `controls` as `annotation.frame.add` and answers for the actual pick. `annotation.check` uses the same rules and reports a mismatch as a finding. Existing designs keep opening, and nothing is deleted or refused after the fact. The first rules only need the exact surface type and the angle between two faces.

| Pick | Offer first | Offer | Say why not |
|---|---|---|---|
| Flat face, no datums yet | flatness, make it datum A | surface profile | roundness, cylindricity, position, runout |
| Flat face, datum parallel to it | parallelism | flatness, surface profile | perpendicularity |
| Flat face, datum square to it | perpendicularity | flatness, surface profile | parallelism |
| Flat face, datum at another angle | angularity | flatness, surface profile | parallelism, perpendicularity |
| Hole or boss | position of the axis with ⌀ zone | perpendicularity or parallelism of the axis, cylindricity, roundness | flatness |
| Hole or boss, datum axis on the same line | runout | position; concentricity (ISO only) | flatness |
| Slot or tab (two parallel faces) | position of the middle plane | symmetry (ISO only) | roundness, cylindricity, ⌀ zone |
| Cone | surface profile, roundness | runout with a datum axis | flatness, cylindricity |
| Free-form face | surface profile | line profile | the other form tolerances |
| Straight edge | straightness | line profile | flatness, cylindricity: pick the face |

Two rules keep it from getting in the way. An unusual but valid choice stays available under all types, with a note. A suggestion never fills in a value or a datum by itself.

**Tests:** each row above through the command and the panel with the same answer, each case in the first table as a finding, and no finding for a correctly toleranced plate. The first PR is the one for a design review, because it adds rule names to the command's reply. Showing the suggestions in the panel would be a second PR with a UI review.

---

_Added on 24 December 2026:_

## Next step: suggestions from what a face is for (#36625)

The rules above are in #38946. They answer "what fits this shape?". #36625 asks a step further: "this is a bearing seat, what does it need?" Shape alone can't answer that. The person has to say what the face does.

**Behaviour** (sketch, not a screenshot):

```text
Function of the selected faces
  Bottom face     rests on the housing
  Bore 1          centres the part
  Bore 2          stops it from turning

Suggested                                       Reason
  [x] Bottom face is datum A                    largest contact, 3 of 6 directions held
  [x] Bore 1 is datum B                         2 more held
  [x] Bore 2 is datum C                         last one held
  [ ] Bore 1 perpendicular to A      value ?    centring face, next to A
```

- Only what is ticked is created, in one undo step, with the normal annotation commands.
- **A suggestion has no value.** The person types it. SolidCraft doesn't know loads, machines or cost.
- What each datum holds is calculated from the geometry. The table is on screen, so the person can change the order and see the effect.
- Existing annotations are never changed. A conflict is listed.

**Saved format.** Only the function is saved, apart from the annotations, because it stays useful without them:

```json
"roles": [ { "id": 51, "component": 0, "group": { "id": 12 }, "role": "centres" } ]
```

It uses the [groups of faces](https://github.com/tangency-labs/solidcraft/issues/36552#issuecomment-8030890714) (#36552). Suggestions, also rejected ones, are not saved and never reach a drawing or a STEP file. A version without this feature does not read the annotations of a design that uses it. It says so and keeps them when saving. I tested this with 0.71.0 and a file with a made-up field. Designs that don't use it are not affected.

**Commands**

| Command | Purpose |
|---|---|
| `annotation.role.set`, `.clear`, `.list` (new) | The function of a face or group |
| `annotation.suggest` (new, read-only) | Suggestions with reason, and the command that would create each one |

There is no separate command to accept. A script runs the commands it wants, for example with `batch`.

**First functions:** rests on, centres, stops from turning. They are enough for a plate with two locating holes. Bearing seat, seal, thread and press fit each need a checked source for what is suggested, so they follow one at a time.

**Not chosen:** guessing the function from the shape. A hole can centre, hold a screw or save weight.

**Tests**

- [ ] The plate above gives A, B, C in this order. Without Bore 2, the turning is reported as free.
- [ ] Cancelling leaves the file unchanged.
- [ ] Every suggestion passes `annotation.check` once a value is entered.

**Pull requests:** 1. Roles and the calculation of what is held. 2. `annotation.suggest` for the three functions. 3. The panel. All after #38946 and #36552.

**Question for the maintainers:** Should the function of a face be saved in the design? I recommend yes. The next person sees why a datum was chosen, and the suggestions can be repeated after a change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

