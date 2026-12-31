# PR 44945: Bericht zu den zehn Hinweisen

Basis: PR-Kopf `8a0ec0f6e27c58a23d777ea4c686217b045936b8`. Drei Commits direkt darauf, ohne `pr-text`, `main` nicht gemergt:

1. `cac08ed6acc1453168bc2acd0b3192dd0ef7e1c7` Leser (`solidcore-step`, `kernel-solidcore`)
2. `f7321b6977668f2ec66a332f03634c33bbe9543e` Antwort der Befehle (`engine`, `docs/step-import.md`)
3. `5c09fde9c76ce6aeb285026fdad417232dd4c5d7` Meldung (`ui-egui`), neuer Kopf

Neun Hinweise sind echt und behoben, einer ist unberechtigt.

"Nachgestellt" heißt: Der neue Test lief auf dem unveränderten Code und schlug dort fehl. "Am Code bestätigt" heißt: Der Fehler ist im Code nachgelesen, der neue Test lief nur mit der Korrektur.

| Nummer | Echt | Commit | Nachweis | Test |
|---|---|---|---|---|
| 5105122034 | ja, schwer | 1 | nachgestellt: ein Körper mit verlorener Schale bekam die 12 Flächen anderer Körper | `a_lost_shells_number_is_not_given_to_other_faces`, `a_gathered_shell_takes_no_number_the_file_asks_for` |
| 5105122022 | ja, schwer | 1 | nachgestellt: 6 statt 7 Flächen | `a_face_a_pmi_record_names_comes_in_when_its_shell_is_lost`, `only_what_holds_topology_owns_a_face_of_a_damaged_file` |
| 5105122043 | ja | 1 | nachgestellt: verlorene Schale zählte als fehlende Fläche | `faces_whose_solid_or_shell_is_lost_come_in_as_one_part` (erweitert) |
| 5105122055 | ja | 1 | nachgestellt: doppelt gewendete Fläche zählte als fehlend | `a_face_turned_twice_is_not_counted_as_missing`, `listed_faces_are_the_ones_under_oriented_faces` |
| 5105122027 | ja | 1 | am Code bestätigt | `a_loop_named_by_many_bounds_joins_its_faces_once` |
| 5105121995 | ja | 2 | am Code bestätigt | `a_step_xml_assembly_counts_the_faces_of_its_whole_files_beside_the_damaged_ones` |
| 5105122011 | ja, Bedienfehler | 2 und 3 | am Code bestätigt | `a_later_file_does_not_get_the_earlier_ones_unit`, `an_assemblys_message_says_which_file_lost_what`, `split_to_files_of_a_damaged_file_keeps_what_it_lost_in_the_reply` |
| 5105122014 | ja, Bedienfehler | 3 | am Code bestätigt | `the_message_stays_with_the_design_it_is_about` |
| 5105122001 | ja | 3 | am Code bestätigt | `a_linked_file_shows_the_message_and_a_programs_open_does_not` |
| 5105121987 | nein | keiner | siehe unten | keiner |

## Antwortvorschläge (Englisch)

- **5105122034**: Confirmed and fixed in cac08ed6ac. A new shell now skips every number that a record of the file still refers to. Numbers of unreadable records that nothing refers to can still be used, because nothing in the file asks for them.
- **5105122022**: Confirmed and fixed in cac08ed6ac. In a damaged file only records that hold topology own a face (solids, shells, face sets, representations). Tolerances, notes and tessellated links do not. Whole files use the unchanged rule.
- **5105122027**: Fixed in cac08ed6ac. The edges of a loop are looked at once, however many bounds name it.
- **5105122043**: Fixed in cac08ed6ac. A shell that cannot be read is no longer counted as a face. The part still gets the "needs repair" mark.
- **5105122055**: Fixed in cac08ed6ac. The count and the import use the same function to go through oriented faces, with the same limit of four.
- **5105121995**: Fixed in f7321b6977. `faces_read` covers all part files of the assembly, whole ones too.
- **5105122011**: Fixed in f7321b6977 and 5c09fde9c7. The message is built only from the reply of its own import. The reply has two new fields, `unit_assumed` and, for STEP XML, `files`.
- **5105122014**: Fixed in 5c09fde9c7. The message closes when its design is replaced and shows only over the tab of its design.
- **5105122001**: Fixed in 5c09fde9c7. A design link counts as opened by a person and shows the message. Opens by a program stay silent.
- **5105121987**: No change. `xtask/src/assets.rs` exempts `assets/locales/pending/` from the attribution rows, and `cargo xtask assets` passes.

## Was sich für Nutzer der Befehle ändert

`incomplete` in der Antwort von `doc.open` und `file.insert_step` hat zwei neue Felder. Beide fehlen, wenn sie nichts sagen:

- `unit_assumed: true`, wenn die Längeneinheit verloren ist
- `files`, nur bei STEP XML: je beschädigter Teiledatei `source_file`, `ends_early` und gegebenenfalls `unit_assumed`

Antworten für heile Dateien bleiben unverändert.

## Prüfungen

Alle auf dem Inhalt von `5c09fde9c76ce6aeb285026fdad417232dd4c5d7`.

| Crate | Tests |
|---|---|
| `solidcore-step` | alle: 579 bestanden, 2 ignoriert |
| `solidcraft-kernel-solidcore` | STEP-Leser: 426 bestanden, 6 ignoriert |
| `solidcraft-engine` | `import` 504, `step` 570, `cmd::file` 391, `schema` 470 bestanden (Filter überschneiden sich) |
| `solidcraft-ui-egui` | `incomplete_file` 6, `import` 173, `file_load` 170, `documents` 206 bestanden |
| `solidcraft-doc` | alle: 3542 und 1 bestanden, 41 und 1 ignoriert |

- Clippy mit `-D warnings --all-targets` für `solidcore-step`, `kernel-api`, `kernel-solidcore`, `doc`, `engine` und `ui-egui`: sauber. Damit sind auch alle Testdateien dieser Crates einmal geprüft.
- wasm: `solidcraft-ui-egui` und `solidcraft-web` lassen sich für `wasm32-unknown-unknown` prüfen (`cargo check`).
- `cargo fmt --check` in beiden Arbeitsbereichen, `xtask lists`, `assets`, `mesh-decisions`, `app-geometry`, `layers`, `ui-containers`: bestanden.

Nicht gelaufen: `cargo xtask ci`, die vollen Testreihen von `engine`, `ui-egui` und `kernel-solidcore`, die Meldung im Browser von Hand. Neue Bilder gibt es nicht, der Text der Meldung für eine einzelne Datei ist unverändert.

Der PR-Text `pr-text/39295.md` ist angepasst (neue Felder, Prüfungen, Commit).
