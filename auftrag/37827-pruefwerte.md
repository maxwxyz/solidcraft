**Concept: a rebuilt timeline is a plan that SolidCraft replays, checks and trial-edits before anyone accepts it**

Covers this issue, #37828 (turned parts) and #37754 (straight extrusions). Recovering single holes and rounds stays with #34801 and #37894. Finding the steps for complex parts can stay with the plugin in #11151.

### The problem

Many different timelines give the same shape. Some of them break on the first edit. A user can't see which kind they got.

### What works today

I tested these cases in SolidCraft 0.71.0 on macOS 27.3 and read the code at `b294063`.

| Test | Result |
|---|---|
| Plate 40 × 24 × 10 mm, ⌀6 bore moved from X 12 to X 13 | Volume (9,317.257 mm³), area (3,331.947 mm²), box and face count stay the same. `inspect.compare` finds 59.721 mm³ on each side. |
| Bushing from #37828, sketch dimensioned by AutoConstrain, `d1` changed from 4 to 5 mm | ⌀12 becomes ⌀14. **⌀8 becomes ⌀10 as well.** `inspect.parameter_variants` reports `ok: true`. |
| Same bushing with one parameter per diameter, `land_2` changed from 8 to 10 mm | Only ⌀8 changes. 1,533.097 mm³, which is 488π. |
| Plate mesh with an R3 corner | The section fit at Z = 5 gives R 2.999489. Convert Mesh gives R 3.000001. |

Equal totals don't prove the right position. A clean rebuild doesn't prove the right dimensions. The plan has to answer both.

The building blocks exist:

- `timeline.export_script` and `solidcraft-cli run` already share a script format, `{"commands": [{"command", "params"}]}`.
- [`inspect.parameter_variants`](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/crates/engine/src/cmd/parameter_sweep.rs#L184) rebuilds a changed design in a copy.
- `model.faces` gives the exact type, axis, radius and area of each face.
- `inspect.compare` cuts both bodies from each other. Its distances are sampled until #36346 lands.

### Proposed behaviour

**The plan.** It holds the commands and says what each one explains:

```json
{
  "version": 1,
  "origin": "inferred",
  "source": {"body": "Bushing", "digest": "sha256:…"},
  "commands": [
    {"command": "parameters.add", "params": {"name": "land_2", "expression": "8 mm"}}
  ],
  "claims": [
    {"step": 9, "source_faces": ["F3:…"], "surface": "cylinder"}
  ],
  "dimensions": [
    {"parameter": "land_2", "measured_mm": 8.0, "status": "measured"}
  ],
  "unresolved": [
    {"source_faces": ["F3:…"], "reason": "the keyway interrupts this cylinder"}
  ]
}
```

- `origin` is `inferred`. It is `exchanged` only when the file itself states the steps (#36634).
- `status` is `measured`, `nominal` or `user`. A rounded value never replaces a measured one unasked.
- Each source face is in `claims` or in `unresolved`. A face in neither fails the check.
- Only modelling commands are allowed. File, plugin and settings commands are refused.

**The check.**

1. The digest must match. If the import changed, the plan is refused.
2. The commands run in a copy of the design. The first failing step is named.
3. Each claimed face is compared exactly: type, position, axis and radius. The tolerance used is shown.
4. `inspect.compare` looks at the whole body. Each differing region is listed.
5. Each trial edit changes parameters. Then it measures what should have stayed: the box, a bore axis, a radius or a face distance.

The answer is `matches`, `differs` or `not_checked`, with the reason. A comparison that stops at its time limit counts as `not_checked`.

**Unresolved faces.** In the first version they block a full rebuild. The user sees them and can still recover single features on the import with #37826.

### Two built-in proposals to start with

**Turned parts (#37828).** This works on exact faces and needs no section.

- All cylinders share one axis, and all planes are square to it.
- Each circular edge gives one point: radius and height. The faces join the points to a closed half profile.
- Every diameter, shoulder and length gets its own parameter, measured from the axis or one end face. This avoids the coupled ⌀8 above.
- A STEP file may split one cylinder into two half faces. Faces on the same surface are joined before the test for a full turn.

**Straight parts (#37754).**

- Two parallel end planes, and all other faces square to them. The profile comes from the edges of an end face.
- A blind bore has a third parallel plane. I checked this with a 7 mm deep bore: after Convert Mesh its floor is still a separate plane at Z = 3. So it can't pass as a through hole.

**Meshes** go through Convert Mesh first and then use the same two proposals. The report adds the deviation of that conversion. If facets remain, they are unresolved.

### Commands

| Command | Input | Output | Changes the design |
|---|---|---|---|
| `inspect.propose_timeline` | `body`, `kinds?` (`turned`, `straight`) | plans, or the reason there is none | no |
| `inspect.check_timeline` | `plan`, `trials?: [{set, keep}]` | result per step, face and trial, differing regions | no |
| `import.rebuild_timeline` | `plan`, `name?` | a new, unsaved design | no, the import stays |

A plugin returns the same plan. Its reply can hold [1 MiB of JSON](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/docs/book/src/dev/plugins.md#limits). So the fixtures in #11151 stay useful, and review looks the same for every source.

### In the app

Right-click the body, then **Rebuild as Timeline**. The normal tool form lists the steps and the dimensions. Hovering a step highlights its source faces. A checkbox per dimension means "keep this". One field tries an edit. OK opens the new design. No new mode is needed.

[Fusion's AutoTimeline](https://help.autodesk.com/cloudhelp/ENU/Fusion-Designs/files/ASM-GENERATE-TIMELINE.htm) also puts the result into a new design. Here a check and a trial edit come before that.

### Saved format

Nothing new in the first version. The result has ordinary features, so older releases can open it. The measured value goes into each parameter's comment, and the timeline folder is named "Inferred reconstruction". A saved link to the source can follow as its own format change.

### Limits

- One solid body, at first up to 2,000 faces and 500 steps. Larger input is refused with the count.
- Work runs outside the window thread and can be cancelled. A cancelled check changes nothing.
- Angles and distances are computed in solidcore. The feature crate only chooses.

### Considered and not proposed

- **Checking totals only.** The moved bore passes.
- **Taking the profile from a section fit.** It is less exact, and one section can miss a blind pocket.
- **A second hole recogniser.** The proposals call `inspect.recognize` from #34801.

### Tests

| Case | Expected |
|---|---|
| Bushing, then ⌀8 → ⌀10 | 416π = 1,306.903 mm³, then 488π = 1,533.097 mm³ |
| Bushing, ⌀12 → ⌀14 | 546π = 1,715.310 mm³, ⌀4 and ⌀8 unchanged |
| Plate with R3 and ⌀6, then R5, then only ⌀8 | 9,297.942, then 9,263.606, then 9,078.031 mm³, always 40 × 24 × 10 mm |
| Pocket part from this issue, pocket 3 → 5 mm | 8,904, then 8,680 mm³, floor 5 mm above the base |
| Moved bore | `differs`, although all totals agree |
| AutoConstrain bushing with "keep ⌀8" | The trial fails and names ⌀8 |

Also: a rotated body, a cylinder in two halves, a keyway, a changed import and a plan with a file command.

### Small PRs, in order

1. `inspect.check_timeline`: replay and exact face check. No new UI and no format change. #11151 can use it right away.
2. Trial edits with `keep`.
3. Proposal for turned parts.
4. Proposal for straight parts.
5. `import.rebuild_timeline` and the form.
6. Plugin replies and mesh input.

### Questions for the maintainers

1. **Is one plan format right for plugins and built-in code?** I recommend yes. Otherwise each source needs its own review.
2. **New design or a component in the open design?** I recommend a new design, as this issue asks. It can't disturb the import.
3. **May a plan with unresolved faces be accepted?** I recommend no for now.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

