# Rippe mit Entwurfsschräge, die „To support“ läuft

Commit `bb783bddf742e4ebface2772587e73eb9f4e3d45`, direkt auf main `05c1612bab731719edc38c64f1e3af9feb575e78`. Er liegt nur auf dem Sitzungszweig `claude/loving-archimedes-x62l8x`. Den Zweig `claude/rib-draft-to-support` habe ich im Fork nicht angelegt, weil ich nur auf den Sitzungszweig pushen darf.

**Der Test besteht auf main ohne Korrektur.** Die Änderung an `find_offset` aus `47c055f984` wird nicht gebraucht und ist nicht übernommen. Der Commit enthält deshalb nur den Test, ohne Co-Authored-By von bherbruck. Die Vorlage stammt aus dessen Review; ob das genannt werden soll, bitte entscheiden.

Gelaufen auf diesem Commit:

- `solidcraft-engine`, der neue Test: 1 bestanden.
- `solidcraft-engine`, die benachbarten Tests zu Rippe entlang der Normalen, Schräge, Enden und Web: 7 bestanden, 0 fehlgeschlagen.
- Clippy mit `-D warnings --all-targets` für `solidcraft-engine`: ohne Fund.

Nicht gelaufen: die ganze Testreihe und die App. Es ändert sich kein Verhalten, deshalb keine Bilder.

## PR-Text

Title: `Test that a drafted rib or web runs to its support like one drawn up to it`

```markdown
## Change

A rib or web that grows along the sketch normal can run on to the next wall: Start and End offer "To support" for it. It can also have a draft, so that its sides lean. Both together had no test. This adds one. Nothing changes for the user.

The test builds a tray and a short line in it, and lets one or both ends of the wall run to the tray's side with a draft of 2°. The wall has to come out with the same volume as one whose line is drawn up to the side. It covers Rib and Web, a line drawn either way, and each end alone.

Part of #36131

Changes a default: no

## Validation

Commit `bb783bddf742e4ebface2772587e73eb9f4e3d45` on `main` at `05c1612bab`.

- The new test `normal_rib_and_web_draft_ends_that_run_to_a_support` passes. Without draft the wall adds 56 x 1.5 x 18 = 1512 mm³. With 2° the volume differs from that by 56 x 18 x 18 x tan 2° = 633.6 mm³, and every wall that runs to its support matches the one drawn whole to 1e-9.
- 7 neighbouring tests of ribs along the normal, draft, ends and webs pass.
- Clippy with `-D warnings --all-targets` for `solidcraft-engine` is clean.

Not run: the whole test suite.
```
