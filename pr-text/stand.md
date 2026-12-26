# Stand zu 39179

Fertig geprüft, keine Änderung am Code nötig; es fehlt nur ein Bau des neuen Kopfs `7446c1f6e694e96c162274433ed66bf6690d7990`, den die CI macht.

Neuer Kopf `7446c1f6e694e96c162274433ed66bf6690d7990`, nur gelesen, nicht gebaut:

- Konflikt in `crates/sketch/src/tolerance.rs` richtig gelöst: `beside` aus dem PR unverändert, der Kommentar zu `suffix` aus main.
- Der Anteil des PR gegenüber main ist auf beiden Köpfen zeilengleich (19 Dateien, +1497/-61).
- Kein Test des PR erwartet „-“ in einem angezeigten Toleranztext. Die Texte sind `80 ±0.1`, `⌀20 H7`, `⌀20 H8`, `⌀25 H7`, `40` und `30° ±0.5`. `LENGTH_MEASURE(-0.1)` ist eine Zahl in der STEP-Datei und bleibt. Keine Korrektur nötig.
- main hat zwischen beiden Köpfen keine Funktion geändert, die der PR benutzt, und keinen neuen Aufrufer von `annotations.has_pmi()` gebracht.

Gebaut und getestet auf `7044b37e2abdfebc11af0b3035ef35757694eae8`:

- `cargo fmt --all --check`: sauber.
- Clippy `--all-targets -- -D warnings` für `solidcraft-sketch`, `-io`, `-doc`, `-engine`, `-ui-egui`: sauber.
- `solidcraft-sketch` vollständig: 1002 bestanden, 0 Fehler, 15 ignoriert.
- `solidcraft-io`, Auswahl `pmi step`: 29 bestanden, 0 Fehler, 1 ignoriert.
- `solidcraft-doc`, Auswahl `sketch_pmi annotation dimension pmi tolerance drawing`: 595 bestanden, 0 Fehler, 2 ignoriert.
- `solidcraft-engine`, Auswahl `drawing_gdt annotation pmi step_metadata insert_step schema cmd::file:: export dimension`: 1727 bestanden, 0 Fehler, 4 ignoriert.
- `solidcraft-ui-egui`, Auswahl `toolbar file_load dialogs_dense export pmi annotation copy_read_audit background`: 652 bestanden, 0 Fehler, 4 ignoriert.
- Alle 17 neuen Tests des PR sind darin enthalten und bestanden (16 in der Engine, 1 in `solidcraft-sketch`).
- xtask `assets`, `lists`, `layers`, `app-geometry`, `mesh-decisions`, `licences --check`, `ui-text-ids`, `ui-containers`, `skills`, `maths-copies`, `raw-files` und die beiden Skripte für `pending`: ohne Fehler.
- Von Hand gelöste Merge-Stellen gelesen: `toolbar.rs`, `file_load.rs`, `cmd/mod.rs`, `annotation.rs`, `annotation_check.rs`. Kein Fehler gefunden.

Nicht gelaufen: das volle `cargo xtask ci`, wasm und die Web-Prüfungen, die CLI-Tests, die übrigen Tests von `-io`, `-doc`, `-engine` und `-ui-egui`.
