# Hinweise auf PR 44957 (#36646)

Commit: `5efc33dd84ea52544f1efc70598a5dd2fe01ec28`, direkt auf `f57a45b77eed9e9553669097be8112b9628730b3`. `main` nicht gemergt, nichts auf den PR-Zweig gepusht, nichts auf GitHub geschrieben.

| Hinweis | Ergebnis | Test |
|---|---|---|
| 5107668558 Quellenzeile für die Sprachdatei | Trifft nicht zu: `cargo xtask assets` verlangt für `assets/locales/pending/` keine Zeile. | `cargo xtask assets` |
| 5107668573 Update Links und Begleitdateien | Trifft zu. Bei einer verknüpften STEP-Datei, die Teile aus anderen nimmt, zählen Lesespeicher und `file_sha256` jetzt den zusammengesetzten Text und damit alle Begleitdateien, auch fehlende. Kein neues Feld im Dateiformat, daher keine Datei in `format/pending`. | `a_linked_file_that_takes_parts_from_others_follows_them` ändert, löscht und ersetzt nur eine Begleitdatei, auch nach Speichern und Öffnen; `a_written_part_file_takes_the_file_that_uses_it_along` |
| 5107668585 STEP XML ohne lesbare Teile | Trifft zu. Die Meldung nennt jetzt auch die Datei, die einem vorhandenen Teil fehlt. | `a_packed_step_xml_takes_its_parts_from_the_archive`, erweitert |
| 5107668595 Format `step.gz` ohne Dateiname | Trifft zu. `step.gz` und `stp.gz` werden als Formatname angenommen. | Formatnamen-Test in `crates/io/src/lib.rs`, erweitert |
| 5107668608 Dateien, zu denen kein aufgelöster Link führt | Trifft zu. Eine Datei, die den gesuchten Namen nicht hat, bringt nichts ein, auch nicht über ihre eigenen Links. | `a_file_no_link_leads_to_adds_nothing`, `a_file_that_gives_nothing_brings_in_no_others`, `a_file_that_does_not_give_the_part_brings_in_no_third_one` |
| 5107668634 Kommentar in `stpa.ini` | Trifft zu. Der Wert endet am ersten `;` außerhalb von Anführungszeichen. | `a_main_file_that_is_not_there_is_refused_by_name`, erweitert |
| 5107668646 langer Index | Trifft zu. Doppelte Namen kosten nicht mehr quadratisch Zeit, und Abbrechen wirkt auch hier. | `a_long_index_is_read_once_and_can_be_cancelled` |
| 5107668658 `queue` im Browser | Trifft zu, der Browser-Bau war dadurch kaputt. Dort läuft die Antwort jetzt über `begin_request`, wie bei `open_elsewhere.rs`. | `cargo check --target wasm32-unknown-unknown -p solidcraft-ui-egui -p solidcraft-web`, bestanden |
| 5107668674 Exportendungen | Trifft zu, der Test war veraltet. Erwartet werden `step` und `stpz`. | `each_export_format_has_a_key_that_starts_it` |
| 5107668681 Handbuch, Hauptdatei | Trifft zu. Die Reihenfolge steht jetzt vollständig da. | Text |
| 5107668694 einzelner Verweis statt Liste | Trifft zu. Eine Instanz, deren einzige Darstellung wegfällt, fällt jetzt mit weg. | `an_instance_goes_with_the_one_representation_it_takes` |
| 5107668702 übrig gebliebene Körper | Trifft zu. Körper samt Schalen und Flächen, die nur zu weggelassenen Darstellungen gehören, werden nicht mehr als lose Körper gelesen. Gemeinsam genutzte bleiben. | `products_of_a_linked_file_that_no_link_uses_stay_out`, erweitert |
| 5107668708 Kommentar neben einem entfernten Eintrag | Trifft zu. Das Komma wird an seiner Stelle im Text gefunden, nicht über die Nachbarzeichen. | `an_item_goes_with_its_comma_past_comments` |

## Was lief

- `solidcore-record`: alle Tests, 135 bestanden, 4 übersprungen; die vier neuen oder erweiterten Tests zu den Verknüpfungen schlagen ohne die Korrektur fehl. Bei den übrigen neuen Tests ist diese Gegenprobe nicht gemacht.
- `solidcraft-io`: alle Bibliothekstests, 1805 bestanden, 8 übersprungen.
- `solidcraft-engine`: alle 3875 Integrationstests, 3856 bestanden, 10 übersprungen, 9 fehlgeschlagen. Die neun (`sheet_3d_first::check_1` bis `check_8`) stehen in `tests/KNOWN_FAILING_TESTS`.
- `solidcraft-engine`, Modultests zu Verknüpfungen, Import, Dateien und STEP: 977 bestanden, 9 übersprungen, darunter neu `a_written_part_file_takes_the_file_that_uses_it_along`.
- `solidcraft-ui-egui`, Modultests zu Laden, Werkzeugleiste, Import und Sprachdateien: 628 bestanden, 3 übersprungen.
- `cargo check --target wasm32-unknown-unknown` für `solidcraft-ui-egui` und `solidcraft-web`: bestanden.
- Clippy mit `-D warnings`: `solidcore-record` und `solidcraft-io` mit `--all-targets`; `solidcraft-doc`, `solidcraft-engine` und `solidcraft-ui-egui` mit Bibliothek, Beispielen und Integrationstests; dazu jedes Testmodul in Engine und Oberfläche, je Crate in drei Teilen. `items_after_test_module` erscheint dabei nur durch das Aufteilen und nur in Dateien, die nicht geändert sind.
- `cargo xtask fmt --check`, `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `assets`, `skills`, `licences --check`, `i18n --check --no-registry` und `scripts/test-format-pending.sh`: bestanden.

Nach den Läufen von `solidcraft-io` und wasm32 wurde in `links.rs` noch ein `match` als `if let` geschrieben (Clippy), ohne anderes Verhalten. Nach den Integrationstests kamen in der Engine nur noch ein Import und ein Test in `component_link_reads_tests.rs` dazu.

## Was nicht lief

- `cargo xtask ci` als Ganzes, macOS, Windows, Testziele mit den Merkmalen `solidcore`, `raytrace-cpu`, `solver-profiling`, `bench-support`.
- Der ungekürzte Testbau von Engine und Oberfläche in einem Stück: braucht mehr als 15 GB. Ersatz sind die drei Teile oben.
- `solidcraft-cli`, `solidcraft-mcp` und `step_export_regressions` nicht erneut; zuletzt auf dem inhaltsgleichen Vorgänger von `f57a45b77e` bestanden.

## Hinweis

`file_sha256` gilt bei einer Verknüpfung, deren Datei Teile aus anderen nimmt, jetzt für den zusammengesetzten Text. Solche Verknüpfungen gab es vor diesem PR nicht, weil diese Dateien abgelehnt wurden. Ein älteres Design muss deshalb nicht umgeschrieben werden.
