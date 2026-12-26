<!-- DRAFT, do not use yet: the results, the reply of the real call and the commit (the @@ marks) are still missing. -->

## Change

A part's dimensions, datums and tolerances can sit on the 3D model itself (PMI, product and manufacturing information). When a new version of the part arrives, someone has to find out what became stricter, what became looser and what only looks different. Until now that meant reading two models side by side.

This adds one command, `annotation.compare`. It reads a saved version of a design and lists what became of every dimension, datum feature and feature control frame in the open design. It is for scripts, plugins and the assistant. It only reads: it opens no dialog, changes neither design and writes nothing. There is no window and no report yet.

Part of #36628.

Changes a default: no

**What each row says**

| Result | Meaning |
|---|---|
| `unresolved` | Not known. Several could be it, or its face isn't found. Never read as equal |
| `moved_to_other_faces` | The same requirement, on other faces or edges |
| `changed` | Different in a way that is neither tighter nor looser: another datum order, another modifier, another size, a trimmed face |
| `tighter`, `looser` | The new limits lie inside the old ones, or the other way round |
| `added`, `removed` | Only in one of the two versions |
| `presentation_only` | Only its place, its leader or how its limits are written |
| `unchanged` | The same |

Each row has the old and the new value, the faces, and every reason on its own with its difference. A bore that got a tighter tolerance and a moved leader has two reasons, not one.

**How two versions are matched**

- First by the annotation's id and its component. An id alone isn't trusted: if the two have neither a face nor a datum letter in common, a better counterpart is looked for first.
- Then by type, datum letters and face names, only where exactly one fits. `matched_by` names the way, so these can be shown as proposals to confirm.
- Where several fit, all of them stay `unresolved` and list up to 20 candidates.
- If the two files have no feature in common, nothing is matched and a warning says so.

**What is compared**

- Values are compared in mm and degrees. Showing a design in inches instead of mm changes nothing.
- Tighter and looser are only said of the same size on the same faces.
- A trimmed flat face gives the area it lost and the area it gained. A curved face gives its old and new area.
- Without `path`, the design's own file is used: what changed since the last save.

**What it doesn't do yet**

- Notes, and where a component is placed in an assembly, aren't compared.
- Fit codes such as H7 are compared as text. Their limits in mm aren't known here.
- On a curved face, lost and gained area aren't told apart.
- A design file keeps no older versions inside, so there is no choice of revision, only of a file.
- Window, review marks and the supplier report of #36628 are left for later steps.

Limits: 20,000 requirements per version, 1,000 rows per reply (200 if not given, `offset` for the next ones), 2,000 changed faces and edges measured. What is past the last limit is `unresolved`, with the reason.

The command also joins the lists of commands that read a file, so a plugin or the assistant needs the same permission for it as for other file reading.

## Validation

@@VALIDATION@@

## Screenshots of the behavior (when observable)

There is nothing to see in the window. This is a real call on the command line.

The part is a block of 80 × 40 × 30 mm with a ⌀12 bore, three datums, one dimension and three frames, saved as `before.sc`. Then four things were changed and it was saved as `after.sc`:

1. the bore's tolerance from ±0.05 to ±0.02,
2. the datum order of the profile frame from A, B, C to A, C, B,
3. the leader of the cylindricity frame, to the other side of the same bore,
4. a notch, 20 mm long, cut into the top.

```
solidcraft-cli exec --in after.sc annotation.compare '{"path": "before.sc"}'
```

The reply, shortened to the changed rows and their reasons:

@@REPLY@@

By hand:

- Bore: 12 ± 0.05 is 11.95 to 12.05, 0.10 wide. 12 ± 0.02 is 11.98 to 12.02, 0.04 wide. Difference −0.06 mm.
- Top: 80 × 40 = 3200 mm². The notch takes 20 × 40 = 800 mm², 2400 mm² are left.
- Back, datum C: 80 × 30 − π × 6² = 2286.90 mm². The notch takes 20 × 10 = 200 mm².

The checksum of `before.sc` was the same before and after the call.

## Integration status

- Based on `main` at 47d91ba1d8, start commit 17a427ae84. `main` hasn't been merged in since.
- Code commit: @@CODE@@.
- No design format change, no new dependency, no new window or setting.
- The command's name and messages are in `assets/locales/pending/pmi-compare-versions.json`.
- The matching works with the ids designs have today. If #36632 brings ids that survive more edits, more rows can be matched for certain.
