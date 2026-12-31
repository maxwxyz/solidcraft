# Bericht 44671 (#36919), dritte Runde

Neuer Kopf: `877d23a96ff951f1ac09e0c9528d4cd52ee4863e`, ein Commit auf `3ca19bf4d5cc0297ec15bd204bb2a3304b614fea`. main ist nicht gemergt, der PR-Zweig nicht angefasst, auf GitHub nichts geschrieben.

Gegen die Basis `a5a2ebbfa8` bleiben 53 Dateien, +551/-220, davon neu nur `crates/doc/src/body_list.rs`. Vom Ansehen ist nichts mehr dabei: keine Befehle, Menüs, Texte, Schemas, Dokumentation oder Listeneinträge.

## Abweichung vom Auftrag: der Commit enthält mehr als 0c8dcd7b51 und 2c9102e919

`0c8dcd7b51` teilte die Körper nicht so, wie sein Text es sagte. Mein neuer Test war damit rot:

- **Beim Auswerten** schrieb jeder Schritt Bauteil, Namen und Merker neu in jeden Körper, meist denselben Wert. Dadurch wurde jeder Körper wieder kopiert.
- **Beim Öffnen eines gespeicherten Modells** passierte das bei Körpern aus Box und Extrusion.

Jetzt wird nur noch geschrieben, was sich ändert (`eval.rs`, `eval_parallel.rs`, `eval_more.rs`, `model_cache.rs`, dazu `find_mut`, `filter_mut` und `from_mut` in `BodyList`). Die Zahlen der zweiten Runde (minus 26 und minus 46 Prozent) sind damit überholt.

## Speicher und Zeit

Warm, Median aus 7 Läufen, jede Datei mit der Version gespeichert, die sie öffnet:

| Entwurf | Basis | neu | Speicher |
|---|---|---|---|
| `bench-agent`, 1.280 Körper (zwei Reihen) | 2.569 und 2.535 ms, 1.147 MB | 2.500 und 2.502 ms, 388 MB | minus 66 Prozent |
| ein Teil mit 600 Körpern, 1.800 Schritten | 9.700 ms, 2.400 MB | 9.474 ms, 1.591 MB | minus 34 Prozent |

Die Zeiten sind im Rahmen der Streuung gleich. Mit 60 Körpern und 180 Schritten ändert sich nichts (219 und 217 MB).

## Geprüft an 877d23a96f

- Neuer Test `the_steps_of_a_timeline_share_the_bodies_they_leave_alone`: grün, auf der Basis rot („body 0 after step 3“).
- `doc`, alle Tests: 3.505 bestanden, 42 ausgelassen.
- `engine`, alle Unit-Tests: 16.630 bestanden, 56 ausgelassen, 4 rot. `integration`: 3.794 bestanden, 10 ausgelassen, 9 rot.
- `cli`, Unit-Tests und `integration`: 305 bestanden, 1 ausgelassen, 1 rot. `io`, alle Tests: 1.808 bestanden, 8 ausgelassen.
- `kernel-solidcore`, alle Unit-Tests: 3.210 bestanden, 21 ausgelassen, 3 rot.
- Clippy `--all-targets -D warnings` für `doc`, `engine`, `ui-egui` und CLI: sauber. `cargo fmt --check`: sauber.
- `xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `i18n --check`, `wasm` (61 Crates): bestanden.

Die roten Tests:

- 13 stehen in `tests/KNOWN_FAILING_TESTS` (`fillet_fit_taper`, neunmal `sheet_3d_first`, drei Ecken-Tests).
- 2 scheitern nur, weil hier als root getestet wird. Als normaler Benutzer sind beide grün.
- `a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` ist in dieser Umgebung auch auf der Basis rot.
- **Nicht ganz geklärt:** `checks_on_random_drives_match_fresh_measurements` war im Gesamtlauf einmal rot (gezählter Aufwand 2.970 statt 2.973). Einzeln war er 400 von 400 Mal grün, auf der Basis ebenso. Der Test zählt Rechenaufwand, und den beeinflussen Zwischenergebnisse, die sich Tests in einem Prozess teilen. Das ist die wahrscheinliche Ursache, auf der Basis nachgewiesen ist sie nicht.

Nicht gelaufen: die Tests von `ui-egui` (andere Sitzung), `action_matrix` und `naming_corpus` der CLI, die ganze lokale CI, Windows, macOS, die Web-App.

## 3ae89dcee7

Ohne das Ansehen hat der Commit keinen Nutzen: Er liest nur bei gespeicherten Körpern weniger, und die gibt es ohne das Ansehen nicht. Er bleibt draußen.

## Texte

- `pr-text/44671.md` ersetzt `pr-text/36919.md`.
- `pr-text/36919-kommentar.md`: Kommentar für das Issue.
- `issue-kernel-corner-tests.md` ist gelöscht: Die drei Tests stehen auf main `c859e9db22` schon in `tests/KNOWN_FAILING_TESTS`.
- `issue-construction-point-corner.md` bleibt vorerst. Auf main `c859e9db22` ist der betreffende Zweig für `GeoRef::Vertex` in `crates/doc/src/construct.rs` unverändert. Gelesen, dort nicht ausgeführt.

## Offen für Max

Der Zweig `claude/open-for-viewing-parked` ist nicht angelegt. Diese Sitzung darf nur auf `claude/bold-bohr-uqo4rm` pushen, einen weiteren Zweig kann nur Max freigeben. Verloren ist nichts: `87455a84264a49e1bf03d047f5068c441c71ac8c` ist in der Geschichte dieses Zweigs enthalten.
