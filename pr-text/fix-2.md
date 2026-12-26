Title: Deleting a placement no longer hands its contacts, named selections and hidden state to another one

Fixes #41583

## Change

Placements of a component are numbered (`Part:1`, `Part:2`, ...), and a number is used again after its placement is deleted. The bodies are named after the placement, and intended contacts, named selections and the display state (hidden, locked, see-through) are stored under these names. So after a delete they could apply to a different part. In the worst case a real clash was reported as "intended".

When placements are deleted, the design now follows what is stored by name:

- What was stored for a body of the deleted placement is marked as gone. An intended contact then shows as not found and a named selection skips the item, also after a new placement gets the same name. Both states exist already and are saved and shown as before.
- When the first placement is deleted, the next one takes over the plain body name (`Block (Part:2)` becomes `Block`). Contacts, named selections and the display state of that second placement move to its new name, and those of the deleted one no longer apply to it.
- Undo restores everything in one step.

The numbering itself stays as it is, so names in existing scripts and designs do not change.

Not part of this change:

- A design that already has a wrong contact or selection from an earlier delete keeps it. The file does not say which placement was meant.
- A placement can also disappear without a delete, for example when a pattern gets fewer copies or a linked file is read again with fewer parts. These cases behave as before.
- A body taken out by a Remove feature is not marked as gone, because it comes back when that feature is deleted.

## Validation

Built with the `ci` profile on Linux x86_64 at 23dfac997e, which holds the fixes for #41582, #41583 and #41584 together on `main` d3f0f86edc. The engine tests ran each in its own process, as in CI. The other crates were built from an earlier commit of the same branch with the same code in them.

- The two new tests in `crates/engine/src/cmd/delete.rs` pass: `a_new_placement_does_not_take_a_deleted_ones_contacts_and_named_selections` and `what_is_kept_by_name_stays_with_its_placement_when_the_first_one_is_deleted`. Both also undo the delete and compare with the state before.
- `solidcraft-engine`, all tests for delete, intended contacts, named selections, interference, clearance, placements, visibility, opacity and isolate: 636 passed, 0 failed, 10 ignored.
- `solidcraft-doc`, all tests for component removal, placements and import defects: 53 passed, 0 failed, 2 ignored.
- Clippy with `-D warnings` on the library code of `solidcraft-doc`, `solidcraft-engine` and `solidcraft-ui-egui`: no findings.
- `cargo xtask lists`, `layers`, `mesh-decisions` and `ui-containers`: passed.

The new tests were not run without the fix. The two examples of the issue show the wrong result in release 0.73.0, and the pictures below show the second one before and after.

Not run: the full test suite, the browser build, and Clippy on the test code.

## Screenshots of the behavior

Three placements of a block. The first one is saved as the named selection "First", then deleted, then "First" is applied. In release 0.73.0 this selects the second block.

| Before (release 0.73.0) | After |
|---|---|
| `bilder/2-named-selection-before-1280x720.png` | `bilder/2-named-selection-after-1280x720.png` |
| `bilder/2-named-selection-before-960x600.png` | `bilder/2-named-selection-after-960x600.png` |

The first block is hidden, then its placement is deleted. In release 0.73.0 the second block disappears.

| Before (release 0.73.0) | After |
|---|---|
| `bilder/2-hidden-before-1280x720.png` | `bilder/2-hidden-after-1280x720.png` |
| `bilder/2-hidden-before-960x600.png` | `bilder/2-hidden-after-960x600.png` |

## Integration status

Complete in this pull request. No new command, text or setting, and no change to the design format.

Changes a default: no

🤖 Generated with [Claude Code](https://claude.com/claude-code)
