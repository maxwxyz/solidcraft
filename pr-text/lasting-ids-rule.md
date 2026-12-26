## Change

This adds the rule that gives a part, a placement, a face, an edge or a requirement (a PMI tolerance, datum or dimension) an ID that stays the same from one export to the next. It is the first of a series, for design review.

**Why someone needs this.** An inspector measures the two ⌀6 bores of a bracket and stores the results in the measuring software. A week later the bracket gets a new name and a slot, and is exported again. Today the numbers in the new STEP file are different, so nothing says which result belongs to which bore. With a lasting ID, the bore `F2:bore:side:0` is `a75ca08d-a456-515b-a39e-bc4184fe5e28` in both files.

**What you can see now: nothing.** No command, no export and no saved field uses the rule yet. This PR only settles how an ID is worked out, because that can't change once files with these IDs are out.

**How an ID is made.** It is a version 5 UUID (RFC 9562): SHA-1 over a fixed SolidCraft namespace and a text. The text is a list of parts:

| Item | Parts of the text |
|---|---|
| Product | `product`, design key, component |
| Product version | `version`, design key, component, revision |
| Placement | `placement`, design key, occurrence |
| Face, edge | `face` or `edge`, design key, component, persistent name |
| Tolerance, datum | `frame` or `datum`, design key, annotation |
| Dimension | `dimension`, design key, annotation plane, constraint |

- Each part is written as its length in bytes, `:`, the part and `,`. So `a` + `b,c` and `a,b` + `c` never give one text, whatever a revision or name contains.
- Numbers (`F2`, component 5) are first replaced by the ID that `ObjectId::converted` gives them. The IDs then stay the same when #1017 converts a design.
- Labels, part numbers, file names, positions and entity numbers are never part of the text.
- A bore's wall is written `bore:side:0` with a drill point too. Its name is `bore:side:1` then, because that tool is turned from another profile. A hole as deep as the plate is cut without the point, so a thicker plate would otherwise change the ID. The same holds for a bore at a sketch point, also at one with a long id, whose name has a digest (`point-digest:…`).
- The namespace is the version 5 UUID of `https://github.com/tangency-labs/solidcraft/lasting-ids`, so anyone can check it. It holds no application version, because an ID has to outlast one.

**When it is not certain, there is no ID but a reason.** A wrong ID would move a measurement to another bore without a message. The reasons are:

- the name was worked out from geometry (`exact: false`),
- only a number tells it apart (`~2`, `#2`, `face:12`, `split:in:2` for the second curve that split a face, or `rib2` for a rib of a boss),
- the name occurs twice in the component,
- it is a copy in a pattern whose numbers can move,
- the face belongs to a linked design, or was made by no feature.

A bore at a sketch point is named after its point, so it has an ID and keeps it when another point is deleted.

**Split faces.** Each piece has its own ID and also leads to the ID the whole face had. An older link still finds the pieces. Edges of a split face do the same, unless several edges run between the same two faces.

**Found on the way.** The issue says that copies in a two-direction pattern can swap names while `exact` stays `true`. Tests here show three more cases:

- **Copies spread evenly.** Of three bores round an axis, `@F3.1` is the one at 120°. Of six, `@F3.2` is. The same happens in a row over a given extent or total length, in a row up to a reference, and on a path with an extent or even spacing.
- **A pattern of a pattern**, and a mirror of several patterns.
- **Ribs of a boss.** With four ribs instead of two, `rib1` moves from 180° to 90°. The teeth of a splined shaft or hub are named the same way.

All of these get a reason too. Copies in one row with a given step keep their IDs. Placements that a pattern of components makes follow the same rule.

The code is `crates/doc/src/ids/lasting.rs` (the rule) and `crates/doc/src/persistent_name/converted.rs` (a name written with converted IDs). `sha1` becomes a direct dependency of `solidcraft-doc`. It was already in the tree (MIT OR Apache-2.0) and is the same version, so no new crate is added.

Part of #36632.

Changes a default: no

### Example IDs

Design key `014d2pf2db9qqr28t5cy4tqkff`, component 5. The tests hold these values and more.

| Item | ID |
|---|---|
| Product, component 5 | `5b2216c7-0d2b-5103-b02d-6a899a010f45` |
| The same, revision `A` | `3035ffd8-d66d-55e7-87d1-70f6b13f9b7c` |
| Placement 8 | `930341b9-9123-5ad0-9f66-df2d729eb9cf` |
| Placement 9 | `f0eb8644-3779-526a-bf7e-f14645d97dbb` |
| Bore wall `F2:bore:side:0` | `a75ca08d-a456-515b-a39e-bc4184fe5e28` |
| Bore wall `F3:bore:side:0` | `64c04f91-9077-5c6c-a0c9-537aa5cc45d9` |
| Top face `F1:+z` | `6701b73b-c270-5478-9e41-f9b0ae5887b0` |
| Its left piece `F1:+z#[F1:-x,F4:-x]` | `1984d120-0344-5778-96db-1af8bc22a118` |
| Edge `F1:+z\|F2:bore:side:0` | `5c6b078d-7f72-5e59-b0d7-9f978a68a733` |
| Tolerance 7 | `d2d0d9a1-47ba-58ea-87ec-f959dee85fc0` |
| Datum 7 | `b8b2d6d1-c3d3-5eb4-89f3-1a0574fac617` |

### Questions for the maintainers

1. **Does Save As keep the IDs?** I recommend yes, because a copy is often the next revision. A later `document.renew_identity` is for a new part.
2. **Should the design key be shared with #1017?** I recommend yes: one key, added early in its own PR, so both use the same one. The rule already allows a second value for a copied design, because #1017 needs the first one to find old numbers.
3. **What about faces of imported files?** Their names hold only a place in the file (`F2:face:12`). I recommend no ID for now. Giving one later is easy, taking one back is not.

### Limits

- The ID of a piece holds as long as the faces that tell it from the other pieces stay the same. The ID of the whole face still finds it.
- Until #1017 gives new objects random IDs, two git branches can use one feature number for two features. Their IDs would be equal.
- Bodies and faces of linked designs have no ID yet. The issue plans them as later steps.
- A bore with a drill point that starts inside the part begins at a face named `bore:side:0`, like the wall of a bore without a point. The rule tells them apart by the wall and the point of the same bore. If later cuts take both away, that face alone is taken for the wall.
- Being strict costs some IDs that would be safe, for example on the flanks of a splined shaft. An ID can be added later without harm.

## Validation

On commit `a60327ad2c`, Linux, `ci` profile:

| Check | Result |
|---|---|
| All unit tests of `solidcraft-doc` | 3139 passed, 0 failed, 41 ignored |
| Of these, new in `ids::lasting` | 23 passed |
| Clippy with warnings as errors, `solidcraft-doc` with its tests | clean |
| `solidcraft-doc` checked for the browser build (on `f61aefd787`, one text comparison changed since) | passed, no warning in this crate |
| Formatting of the whole workspace | clean |
| The repository's own checks `layers`, `app-geometry`, `mesh-decisions`, `lists`, `licences`, `assets`, `skills`, `package-includes`, `maths-copies`, `raw-files`, `ui-text-ids` | passed |

Not run: the full set of CI checks, and tests of other crates. No other crate uses the new code.

What the tests build and check, on real models:

| Model | Expected and measured |
|---|---|
| Plate 80 × 60 × 12 with two equal ⌀6 bores, part placed twice | 8 faces with 8 IDs, the same in either order of the faces; 2 placements with 2 IDs |
| Design, part, placements, features and body renamed, part number added, height 12 to 10 | every ID unchanged |
| Slot through the top face | 2 pieces with own IDs, both lead to the old ID; the IDs of all other faces unchanged; the upper rim of the bore is found from its old ID |
| Two bores at two sketch points, one point deleted | the other bore keeps its ID |
| Bore 8 deep at a sketch point, in a plate of 8 and of 12, with a 118° drill point; the point's id short, and 98 characters long | one ID for the wall through and blind |
| The same, starting inside a plate of 20 | the face it starts at has its own ID, not the wall's |
| Bore ⌀6 through a plate of 12 and 7, and blind 8 deep in plates of 12 and 30, with a 118° drill point and without | one ID for the wall, `a75ca08d-a456-515b-a39e-bc4184fe5e28`, although its name is `bore:side:0` or `bore:side:1` |
| The same bore starting inside the plate, with the point and without | the face it starts at has one ID of its own, not the wall's |
| 3 bores round an axis, then 6; a row of 3 over 48 mm, then 5 | one bore stays where it is and changes from `@F3.1` to `@F3.2`, so copies have a reason; the first bore keeps its ID |
| Boss with 2 ribs, then 4 | `rib1` moves from 180° to 90° and has a reason; `rib0` keeps its ID |
| Bore pattern 2 × 2, then 2 × 3 | `F2:bore:side:0@F3.2` moves from (32, 8) to (8, 36), so copies have a reason; the first bore keeps its ID |
| Row of 2, then 3 bores, and a mirror of it | the 2 bores (4 with the mirror) that stay keep their IDs |
| Pattern of a pattern, inner count 2, then 3 | a name moves to another bore, so these copies have a reason |

Also tested: converting the numbers of a design (#1017) changes no ID, 5220 lists of difficult parts give 5220 different texts, and hostile names (very long, deeply nested, odd Unicode, largest numbers) never panic or share an ID.

**The pinned values were worked out without this code**, with the version 5 UUID function of Python 3 (`uuid.uuid5`), from the namespace `de6a19bb-5ab0-5c5e-8c9a-434d98b0e9b3` and the text of each item. Any other tool for version 5 UUIDs gives the same. The published example of RFC 9562 (A.4) gives `2ed6657d-e927-568b-95e1-2665a8aea6a2` in both. Three of the texts:

| Item | Text | ID |
|---|---|---|
| Component 5 | `7:product,26:014d2pf2db9qqr28t5cy4tqkff,26:35dwnfy3rbgq3s04a8h47mwh2t,` | `5b2216c7-0d2b-5103-b02d-6a899a010f45` |
| Placement 8 | `9:placement,26:014d2pf2db9qqr28t5cy4tqkff,26:4xh5b4sewcghy9h17e6vkjta76,` | `930341b9-9123-5ad0-9f66-df2d729eb9cf` |
| Wall `F2:bore:side:0` | `4:face,26:014d2pf2db9qqr28t5cy4tqkff,26:35dwnfy3rbgq3s04a8h47mwh2t,39:F4ee1394fn6g3b8c2begvrpsnwd:bore:side:0,` | `a75ca08d-a456-515b-a39e-bc4184fe5e28` |

## Screenshots of the behavior (when observable)

None. Nothing in the app shows or saves these IDs yet.

## Integration status

Built on main `47d91ba1d8`, the commit this PR started from. It has not been merged with a newer main yet. The next step in the issue is the design key, together with #1017.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
