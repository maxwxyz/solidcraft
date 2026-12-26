## Change

A STEP file can say how a part may be handled: it can give the part a security class, such as `confidential`, with a purpose, such as `export controlled`. The file can also be signed. SolidCraft read past both without a word, so someone who opened a supplier's file could not see that it was marked.

After a file is opened or inserted, one message above the others now quotes what the file states:

> This file states handling rules: security class "confidential", purpose "export controlled", for Bracket (revision C, placements: 10).

> The file has 1 signature. SolidCraft didn't check it.

- **It quotes and never judges.** The texts are the file's own. The message never says that something is allowed or forbidden, and nothing is blocked.
- **One class is one entry.** A part that is placed ten times is named once, with ten placements. Files that repeat the same record for every part give one class with all of those parts.
- **Empty records stay out of the way.** AP203 asks for a security class on every part version, so many older files have one with no name and no purpose. These are only in Messages and in the reply.
- **A security class stays on screen** until it is dismissed. A signature alone fades like other messages.
- **Long texts are cut** at 100 characters in the message, with three parts and three classes named. Messages has them whole.
- **`ANCHOR` and `REFERENCE` sections**, which were also passed over in silence, are named in Messages.

`file.insert_step` and `doc.open` give the same in two new reply fields, both in the output schema and absent when there is nothing to say:

- `handling`: a list of `security_class` entries (`level`, `name`, `purpose`, `targets` with placements, `bare` for the empty records) and one `signature` entry with a `count`. Each has a one-line `text`.
- `skipped_sections`: how many `ANCHOR` and `REFERENCE` sections the file has.

The command line prints a note on stderr for each rule. A note is no warning, so `--fail-on-import-warnings` goes on as before.

Where the code is: the parser counts the sections (`solidcore-record`), `solidcore-step` reads the classes, the import adapter adds names and placements, and the engine builds the reply. The import cache has a new version, so an old entry can't hide a mark.

These are steps 1 and 2 of the issue. Not included: usage rights, retention periods, the XML form of AP242, dates and people of a class, and keeping the marks on the part. An export after the import therefore has none of the marks. `docs/step-import.md` says so.

Part of #40825.

Changes a default: no

### Limits

- A class with a strict level but no name and no purpose, such as a bare `secret`, is only in Messages and the reply. The issue asks for that, because the empty records can't be told from it.
- A reply lists the first 100 classes, and the first 100 things each class is on. It says when there are more.
- With `body_index`, the reply still lists the rules of the whole file.
- A signature section that never ends is not counted.

## Validation

On commit `7aeaa89491`, Linux, `ci` profile. The STEP import tests ran on `f2d6be58da`; the commit after it only changes a window test.

| Check | Result |
|---|---|
| `solidcore-record`, all unit tests, with those of the file parser | 102 passed |
| `solidcore-step`, tests of the class reader | 3 passed |
| `solidcraft-kernel-solidcore`, all tests of the STEP import | 338 passed, 6 ignored |
| `solidcraft-engine`, all integration tests of the command schemas | 854 passed |
| `solidcraft-engine`, unit tests of `file.*`, `doc.open` and the schemas (see below) | 274 passed, 4 ignored |
| `solidcraft-ui-egui`, tests of the new message | 5 passed |
| `solidcraft-ui-egui`, tests of the file loader, the texts and the Messages window | 291 passed, 3 ignored |
| `solidcraft-cli`, all integration tests | 214 passed, 1 ignored |
| `cargo clippy --all-targets -- -D warnings` for the eight changed crates | clean, but see below for the engine's unit tests |
| `solidcore/scripts/ci/check_panic_sites.py --base 6634d6af57` | no new site |
| `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `licences --check`, `assets`, `skills`, `package-includes`, `raw-files`, `ui-text-ids`, `i18n --check --cli` | passed |

- The engine's unit tests don't fit in the 16 GB of the test machine as one program. The 274 are those of `file.rs`, `file_split_step.rs` and the schemas, built with the other test modules left out. Clippy ran on them the same way and found nothing in the changed code.
- Two command line tests failed on this machine at first: one needs a user other than root, the other needs the EGL libraries. Both passed once that was given.
- Not run: the full `cargo xtask ci`, the other unit tests of the engine and the window, and the browser build.

What the tests check: a part placed ten times gives one class with 10 placements, records repeated for every part give one class, records with no name and no purpose stay out of the message, long texts are cut in the message and whole in the reply, broken records and records that refer to each other in a circle don't stop the import, signatures are counted and never called valid, a class that is on something the file doesn't name says so, an import from the cache says the same as the first one, and `--fail-on-import-warnings` still passes.

The same file on the command line (`solidcraft-cli eval supplier-brackets.step`):

```
supplier-brackets.step: note: the file states security class "confidential", purpose "export controlled", for Bracket (revision C, 10 placements)
supplier-brackets.step: note: the file states 1 signature, not checked
```

and in the reply of `file.insert_step`:

```json
"handling": [
  {"kind": "security_class", "level": "confidential", "purpose": "export controlled",
   "targets": [{"kind": "part", "name": "Bracket", "revision": "C", "placements": 10}],
   "text": "security class \"confidential\", purpose \"export controlled\", for Bracket (revision C, 10 placements)"},
  {"kind": "signature", "count": 1, "text": "1 signature, not checked"}
]
```

## Screenshots of the behavior (when observable)

Both are of the app built from this branch. The file is an export of a small assembly made for this picture, with the class and the signature added by hand. Before this change the app only said "Opened supplier-brackets".

The message after opening the file (`pr-text/images/step-handling-message.png`):

![The message in the window](images/step-handling-message.png)

The Messages window 42 seconds later, with the message still on screen (`pr-text/images/step-handling-messages-window.png`):

![The Messages window](images/step-handling-messages-window.png)

## Integration status

Built on `6634d6af57`, the claim commit of this branch. It has not been merged with a newer main.

It overlaps with the PR that names what a STEP import leaves out (branch `claude/wizardly-mendel-twclpr`). Both add a reply field to the same commands and stay two messages, so nothing is said twice. A trial merge has conflicts in 15 files, and in all of them both sides stay. Whoever merges second has to:

- raise the version of the import cache once more (both use `SCSTEPI5`);
- let the message of this PR stand above the other one: in `crates/ui-egui/src/lib.rs`, the last argument of `step_handling::say` is also true when the reply has `not_used`.
