Interface texts: … and − instead of typed dots and hyphens, in every language

## Change

Many texts in the window show a sign the way it is typed on a keyboard instead of the sign itself, often beside a text that has it right: `Import...` next to `Export…`, `from -256 to 256`, `-Z` in the Up Axis list of a frame member, `g/cm3`. With this change the translated texts show the proper sign in all languages:

| Before | Now | Texts changed |
|---|---|---|
| `...` | `…` | 371 |
| `-256`, `-90°` | `−256`, `−90°` | 37 |
| `-X`, `-Y`, `-Z` | `−X`, `−Y`, `−Z` | 72 |
| `1e-6` | `10⁻⁶` | 11 |
| `+/-` | `±` | 2 (Vietnamese) |
| `{width}x{height}` | `{width} × {height}` | 2 (Spanish) |
| `g/cm3` | `g/cm³` | 1 (Traditional Chinese) |

Only the texts change. No message id changes, also where the id is the English text, and no line moves. Chinese, Japanese and Korean get the single `…` that their other texts already use.

Left as they are, because the hyphen or the x is right there or belongs to a name: threads (`M5x0.5`, `1/4-20 UNC`), standards (`ISO 7380-1`), ranges (`0-255`), file name patterns (`{design}-{body}`) and Hebrew prefixes joined to a number (`ל-256`).

`cargo xtask lists` now refuses these stand-ins, so they don't come back. It reads the catalogs, the shared catalogs and the pending files, and names the text and the sign to write. It looks for `...`, `+/-`, `mm2`, `mm3`, `cm2`, `cm3`, a hyphen used as a minus in front of a number and one in an exponent. Code in backticks passes.

Two English texts keep their dots for now: `Customize App Bar...` and `Trace Region...`. The program finds their translations by exactly this English text, which is also written in `crates/engine/src/cmd/edit.rs` and `crates/ui-egui/src/browser.rs`. Changing only one of the two would lose the translations. Both are on a short list of exceptions in the check, and the check fails when an entry is no longer needed. Their translations are already changed here.

The other places of the issue, sentences written in the code, are not part of this pull request.

Part of #40334

Changes a default: no

Test change: four expected texts end in `…` now, because the window shows them that way: `Open library…` and `Export design library…` in `dialogs_library_tests.rs`, `Importing with Dutchman…` in `file_load.rs` and `Press a key…` in the scenario `s45_preferences.json`. What the tests check is the same.

## Validation

On commit 3c29ed2905, on Linux:

- `cargo xtask lists`: passes. Run on the catalogs from before this change, the new check reports 422 texts: 371 with `...`, 37 with a hyphen as a minus, 11 with one in an exponent, 2 with `+/-`, 1 with `cm3`. A separate count with a script gave the same numbers. The two Spanish `x` and the 72 axis names were found by hand, the check does not look for them.
- `cargo test -p xtask lists::`: 5 passed. Two of them are new, one with texts that have to be refused and one with texts that have to pass, among them `M5x0.5`, `1/4-20 UNC`, `ISO 7380-1`, `0-255` and Hebrew `ל-256`.
- An entry on the list of exceptions that is no longer needed fails the check: tried by changing the English `Trace Region...` alone.
- `cargo xtask i18n --check --no-registry` and `cargo clippy -p xtask --all-targets -- -D warnings`: clean.
- Every changed text still has its translation: the lookup by English text was rebuilt in a script and run before and after for every text in quotes in the Rust code and every message id, in all languages. 767 results differ, each only by the sign.
- In all 68 changed catalog files the ids and their order are the same as before.
- The window, each test in a process of its own as in `cargo xtask test`, with the `ci` profile and without debug information and optimisation for `solidcraft-ui-egui` (the machine has 15 GB of memory):
  - 1521 of the 12617 tests of `solidcraft-ui-egui`, 5 more are ignored as before: the local library, file loading, translations, shortcuts, Preferences, settings profiles, fonts, frame members, canvases, Forms bridge and pull, and the tests with other languages. All pass.
  - The 217 scenarios, one more is ignored as before. All pass, `s45_preferences` with the changed line among them.
  - In the Frame Member dialog the open Up Axis list shows `−Z` and no longer `-Z`, checked with a scenario that is not part of the change.

Not run: the other tests of the window, the check that every command label has an English text (it needs a built `solidcraft-cli`; no command label changes here, and its English text stays as it was), macOS, Windows and the browser.

## Screenshots of the behavior (when observable)

## Integration status

Branched from `main` at 47d91ba1d8. Newer commits on `main` and other open pull requests were not checked for conflicts. The catalogs are changed by many pull requests at the same time, so each changed line stays where it was. A pull request that adds a new text with a typed stand-in will fail the new check once both are merged, and the message says what to write.
