## Change

Scripts and agents can now ask a design for the lasting IDs of its parts, placements, faces, edges and requirements (PMI tolerances, datums and dimensions). The new read-only command `model.identities` lists them, and for everything without an ID it gives the reason.

**Why someone needs this.** An inspector keeps the results for two ⌀6 bores in the measuring software. The part gets a new name and a slot. With the IDs from this command, the results still find the right bores, because an ID doesn't depend on a name, a position or an entity number. The rule behind the IDs is #40763. This command is the first thing that uses it, so the rule can be tried on real designs before any file holds such an ID.

**The caller gives the key.** An ID is made from a design key and the item. The design saves no key yet, so the caller passes one: 26 characters of lowercase Crockford base32. The same key gives the same IDs, and another design needs another key. A key that only stands for a number, such as `00000000000000000000000001`, is refused, because every design could have it.

| Parameter | Meaning |
|---|---|
| `key` | the design key (required) |
| `component` | only this component's items (0 is the root) |
| `kinds` | only these kinds: `product`, `version`, `placement`, `face`, `edge`, `frame`, `datum`, `dimension` |
| `limit`, `offset` | page both lists |

The reply has two lists:

- `items`: what has an ID, with `id`, `kind`, `component`, and where it applies `object`, `body` and `name`. A piece of a split face also has `whole`, the ID the face had before the split.
- `without`: the same fields with a `reason` in place of the ID. Examples are a copy in a pattern whose numbers can move, a name worked out from geometry, and a linked component.

`items_total`, `without_total` and `truncated` say what a page leaves out.

- **Nothing is saved or exported.** The design, its file and every export stay as they are.
- **Nothing new in the window.** The command needs a key, so command search leaves it out unless its exact id is typed, like other commands for scripts. In the window it reads a copy of the design, so a large design doesn't block it. It counts as a reading, so it is also answered while a linked design has a sketch open in another tab.
- **Names of faces and edges are those of `model.faces` and `model.edges`**, so the lists can be put side by side.

Where the code is: `crates/engine/src/cmd/identities.rs` collects the items, `crates/engine/src/schema/identities.rs` has the input and output schema. How an ID is made and when there is none stays in `solidcraft-doc`, in the rule of #40763.

Builds on #40763, whose commits are in this branch too. This PR's own commits are `97d116a435`, `2b17e74b93` and `972e97980f`.

Part of #36632.

Changes a default: no

### Limits

- The caller has to keep the key. Saving one in the design is the next step in the issue, together with #1017.
- `origin` is always `own`. It is there for the IDs that an imported file brings with it, a later step.
- `name` is a label for people. Only `id` is made to be kept.
- A face has one ID, however often its component is placed. A placement has its own, so the pair of both names one bore of one placement.

## Validation

On commit `972e97980f`, Linux, `ci` profile:

| Check | Result |
|---|---|
| `solidcraft-engine`, all integration tests | 3423 passed, 10 ignored |
| Of these, all tests of the command schemas | 846 passed, 6 of them new |
| `solidcraft-engine`, `hostile_params_never_panic` over every command (on `2b17e74b93`, see below) | passed |
| `solidcraft-ui-egui`, tests of the control channel, of reading on a copy, of linked designs in other tabs and of the texts | 180 passed, 2 ignored |
| `solidcraft-mcp`, all unit tests | 326 passed |
| `solidcraft-cli`, all integration tests | 213 passed, 1 ignored |
| Clippy with warnings as errors, `solidcraft-ui-egui` and `solidcraft-mcp` with their tests, `solidcraft-engine` without its unit tests | clean |
| The repository's own checks `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `licences`, `assets`, `skills`, `package-includes`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n` | passed |

- The engine's unit tests don't fit in the 16 GB of the test machine as one program. `hostile_params_never_panic` was built with most of the other test modules left out.
- 24 of the integration tests need 256 MB of free memory and were refused it while a build ran beside them. Run again on their own, all 24 passed.
- Not run: the full set of CI checks, the other unit tests of the engine and the window, and the browser build.

What the new tests check: a bracket placed twice has the IDs that are pinned in #40763, and keeps them when the design, the part, the placements, the features and the body are renamed; `component`, `kinds`, `limit` and `offset` choose what they should and the totals stay; the copies of a pattern in two directions, their edges and a linked component come with a reason; the pieces of a split face lead to its old ID; tolerances, datums and dimensions have the IDs of the rule; a wrong key, an unknown component and an unknown kind are refused by name; the command is answered for an assembly while the part linked in it has a sketch open in another tab.

### A part before and after a change

A plate 80 × 60 × 12 with two equal ⌀6 bores, saved, then opened again. The part, its body and a bore were renamed, a part number was added, and a slot 4 wide and 3 deep was cut across the top between the bores. Each list comes from its own run of the command line program, with the same key.

| Item | Before | After |
|---|---|---|
| Part | `d7fc867a-8cfa-5207-acce-bff311c7a878` (Bracket) | the same (Holder) |
| Placement | `cae26414-c3da-5796-888a-664cfed5900f` | the same |
| First bore `F4:bore:side:0` | `8d722b24-cb00-57ad-be37-fadcf7c08409` | the same |
| Second bore `F5:bore:side:0` | `4226e503-f3be-59b3-9030-87e566f15b7b` | the same |
| The 4 sides and the bottom | 5 IDs | the same 5 |
| Top face `F3:+z` | `262bc181-b789-595c-b5dc-774bc5f186c9` | 2 pieces with own IDs, both with this ID in `whole` |
| Slot | not there | 3 new faces with new IDs |

One piece of the top face in the second reply:

```json
{
  "id": "4ec26167-5389-5611-be95-fbdff3d68b0e",
  "origin": "own",
  "kind": "face",
  "component": 1,
  "body": "Holder",
  "name": "F3:+z#[F3:-x,F4:bore:side:0,F6:-x]",
  "whole": "262bc181-b789-595c-b5dc-774bc5f186c9"
}
```

## Screenshots of the behavior (when observable)

None. The command shows nothing in the window. The reply above is what a caller sees.

## Integration status

Built on `a60327ad2c`, the head of the code of #40763, which starts from main `47d91ba1d8`. It has not been merged with a newer main yet. #40763 has to go in first.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
