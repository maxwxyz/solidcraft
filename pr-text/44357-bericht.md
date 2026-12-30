# PR 44357: Korrekturen nach dem Review

Kopf `511bdcbeeafc595b9199b97146055ac0934cf9f9`, zwei Commits direkt auf `611baf86367a3b9f5e2b0113b585db5ddc506ff9`:

- `c1617b28fb4255f1369869d3e3edf5b3e9fe8bc0`: die Korrekturen mit Tests.
- `511bdcbeeafc595b9199b97146055ac0934cf9f9`: nur ein Test. `inclined_rib_copied_with_its_component_keeps_to_the_copys_line` schlug auf `c1617b28fb` fehl, weil er statt einer geneigten eine gewöhnliche Rippe anlegte.

Erreichbar über `claude/loving-archimedes-x62l8x`, nicht auf den PR-Zweig gepusht. main wurde nicht gemergt.

Alle sechs Hinweise trafen zu.

## Je Hinweis ein Satz (englisch)

- 5096774837: Copying a component now carries the rib's face, starting point and direction over to the copy, and the line of an inclined rib as well, which was missing on `main` too; tests `rib_on_a_face_copied_with_its_component_follows_the_copys_picks` and `inclined_rib_copied_with_its_component_keeps_to_the_copys_line`.
- 5096774845: The middle or the centre of a sketch curve in a moved component is now read where the sketch is shown, as sketch points are; test `rib_on_a_face_starts_at_a_curve_of_a_moved_component`.
- 5096774854: The arrows now stand on a face of a moved component, found with the same placement as the build; test `rib_foot_stands_on_a_moved_components_face`.
- 5096774859: Start point takes a construction point; checked in `a_rib_on_a_face_reopens_on_a_face_that_moved`.
- 5096774865: Edit Feature finds the face by its saved name, so it stays picked when the plate goes from 10 to 25 mm, and OK changes nothing; test `a_rib_on_a_face_reopens_on_a_face_that_moved`.
- 5096774834: The attribution row for `assets/locales/pending/rib-on-a-face.json` is in `attribution/pending/36498-rib-on-a-face.md`.

## Was lief

Auf `511bdcbeea`:

- `solidcraft-engine`, Tests zu Rippe, geneigter Rippe, Kopieren und Einfügen: 360 bestanden, 0 fehlgeschlagen, 1 ignoriert.
- `solidcraft-ui-egui`, Tests zu Rippe, allen Dialogen und der Zeichenfläche: 954 bestanden, 0 fehlgeschlagen, 1 ignoriert.
- Clippy mit `-D warnings --all-targets` für `solidcraft-doc`, `solidcraft-engine` und `solidcraft-ui-egui`: ohne Fund.
- `cargo xtask` `lists`, `assets`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `ui-text-ids`: bestanden. `ui-text-ids` nennt zwei ältere Zeilen in `crates/ui-kit/src/prefs_navigation_page.rs` als Warnung, nicht aus diesem PR.
- `rustfmt --check` der fünf geänderten Rust-Dateien und `git diff --check`: sauber.

Auf `c1617b28fb` (`solidcraft-doc` ist seitdem unverändert):

- `solidcraft-doc`, Tests zu Rippe und Zwischenablage: 56 bestanden, 0 fehlgeschlagen.

Nicht gelaufen: die ganze Testreihe, der Browser-Bau und die App selbst mit diesen Korrekturen.

## Was sich in der PR-Beschreibung ändert

- Validation: der Commit und die Zahlen von oben.
- Unter „And beside that“, der Punkt mit den Mustern: „Patterns and mirrors of the rib, a root fillet, a draft, a body of its own, a component that is turned and moved, and a copied component.“
- Neuer Satz in Change: „One fix beside it: an inclined rib copied with its component now follows the copied line, not the original's.“
- Integration status: „On `main` at `175ba31447`“ stimmt nicht mehr, bherbruck hat main in den PR gemergt.
- Der Satz zu Konstruktionspunkten als Start point kann bleiben, er stimmt jetzt auch im Fenster.

## Nebenbei gefunden

Eine gewöhnliche Rippe, die in ihrer Skizzenebene läuft, verhindert Paste New der ganzen Komponente. Das liegt nicht an dieser Änderung. Text in `pr-text/issue-rib-paste-new.md`. Mit dem letzten Release nicht gegengeprüft.
