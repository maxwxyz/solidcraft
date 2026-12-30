# Bericht: fünf Bot-Hinweise zu PR 44429 (#36659, Schritt 1)

Commit `fa86e097deb9f35302e152b1475a0c8d5d110d21`, ein Commit direkt auf `7006cd370d100684fe680e66d341b144aaf35389`. Kein main darin. Er liegt nur auf dem Sitzungszweig `claude/trusting-keller-y506ht`; auf den PR-Zweig habe ich nichts gepusht und auf GitHub nichts geschrieben.

Alle fünf Hinweise treffen zu und sind behoben.

## Je Kommentar

- **5094812783, Rechnung in der Engine:** Die projizierte Fläche und die Maße aus Radius und Länge rechnet jetzt solidcore (`cad-geom`, `machine_elements`: `projected_area` und `round_sizes`), denn AGENTS.md verlangt alle Geometrierechnung dort.
- **5094812794, fehlende Umdrehungen:** Fehlt `revolutions` oder `speed`, steht `bushing.running_hours` jetzt immer in `not_calculated`, mit dem Namen des fehlenden Werts.
- **5094812799, kleine Änderung des Lagerabstands:** Eingegebene Werte gehen jetzt mit allen Stellen in `basis` ein; nur am Modell gemessene bleiben auf zehn Stellen gerundet, damit Rundung beim Neuaufbau kein Ergebnis veralten lässt.
- **5094812803, Messung auf dem Fensterfaden:** Der Eintrag in `ON_THE_WINDOW` war falsch, weil die Messung am Modell lange dauern kann; der Befehl läuft jetzt auf einer Kopie des Entwurfs (`READ_ON_A_COPY` in `control_job.rs`).
- **5094812810, Einheiten in der Doku:** `docs/shaft-and-bushing.md` nennt jetzt zu jedem Ergebnis die Einheit, in den Formeln die Umrechnungsfaktoren und dazu ein von Hand gerechnetes Beispiel.

## Tests und Prüfungen auf `fa86e097de`

- Engine, Integrationstests `shaft_and_bushing` und `unit::schema::coverage_tests`: 31 bestanden, 0 fehlgeschlagen. Neu ist `a_small_move_of_a_support_far_from_zero_outdates_the_result` (Beispiel aus dem Hinweis: Lager bei 1e8 mm, Abstand 0,01 statt 0,02 mm, erste Auflagerkraft 500 statt 750 N), erweitert ist `a_standstill_gives_no_hours_and_says_why`.
- Gegenprobe: Mit der Engine-Datei von `7006cd370d` schlagen genau diese beiden Tests fehl, die übrigen 17 bestehen.
- Engine, Bibliothekstests (`hostile_params_never_panic`, `params::`, `cmd::tests::`, `schema::`, `control_pending`): 468 bestanden, 0 fehlgeschlagen.
- solidcore, `cad-geom`, `machine_elements`: 11 bestanden, davon 1 neu.
- Oberfläche (`copy_read_audit`, `command_registry_requires`, `every_command`, `control_job`): 45 bestanden, 1 fehlgeschlagen, 2 übersprungen. Der Fehlschlag ist `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run`; er war in dieser Umgebung schon vorher da und hat mit dieser Änderung nichts zu tun. Bestanden sind `every_reading_runs_on_a_copy_or_says_why_it_stays_on_the_window` und `long_readings_sent_alone_are_answered_from_a_copy_as_on_the_window`, das jetzt auch diesen Befehl auf beiden Wegen vergleicht.
- Clippy mit `--all-targets -D warnings`: ohne Befund für `solidcraft-engine`, `solidcraft-ui-egui` und `cad-geom`.
- `cargo xtask` lists, layers, app-geometry, mesh-decisions, maths-copies und skills: ohne Befund. `cargo fmt --check` für die geänderten Crates: ohne Befund.

## Was nicht lief

- Das volle `cargo xtask ci`, der wasm-Bau und die übrigen Tests der Engine und der Oberfläche. Der wasm-Bau lief zuletzt auf `7006cd370d`.
- Kein Probe-Merge mit main für diesen Commit.

## Überholte Sätze der PR-Beschreibung

- „18 new tests, all pass“: In der Engine sind es jetzt 19.
- „solidcore, `cad-geom`: 10 new tests“: Es sind jetzt 11.
- „and the hours a number of revolutions takes. At a speed of 0 there are no hours, and the reply says why.“: stimmt noch, unvollständig ist es ohne den Fall fehlender Umdrehungen, der jetzt auch genannt wird.
- „It shows whether a value has changed since (`outdated`)“: Ergänzen, dass eingegebene Werte mit allen Stellen zählen und gemessene auf zehn.
- Neu und nirgends erwähnt: Der Befehl liest im Fenster auf einer Kopie, das Fenster wartet also nicht auf die Messung.
