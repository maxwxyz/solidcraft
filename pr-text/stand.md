# Stand zu 39179

Es fehlen nur noch die Oberflächentests (`solidcraft-ui-egui`), sie bauen auf `7044b37e2abdfebc11af0b3035ef35757694eae8`; auf dem neuen Kopf ist nichts gebaut.

Neuer Kopf `7446c1f6e694e96c162274433ed66bf6690d7990`, nur gelesen:

- Konflikt in `crates/sketch/src/tolerance.rs` richtig gelöst: `beside` aus dem PR unverändert, der Kommentar zu `suffix` aus main.
- Der Anteil des PR gegenüber main ist auf beiden Köpfen zeilengleich (19 Dateien, +1497/-61).
- Kein Test des PR erwartet „-“ in einem angezeigten Toleranztext. Die Texte sind `80 ±0.1`, `⌀20 H7`, `⌀20 H8`, `⌀25 H7`, `40` und `30° ±0.5`. `LENGTH_MEASURE(-0.1)` ist eine Zahl in der STEP-Datei und bleibt. Keine Korrektur nötig.
- main hat zwischen beiden Köpfen keine Funktion geändert, die der PR benutzt, und keinen neuen Aufrufer von `annotations.has_pmi()` gebracht.

Bisher auf `7044b37e2a`, ohne Änderung am Code:

- `cargo fmt --all --check`: sauber.
- Clippy `--all-targets -- -D warnings` für `solidcraft-sketch`, `-io`, `-doc`, `-engine`, `-ui-egui`: sauber.
- `solidcraft-sketch` vollständig: 1002 bestanden, 0 Fehler, 15 ignoriert.
- `solidcraft-io`, Auswahl `pmi step`: 29 bestanden, 0 Fehler, 1 ignoriert.
- `solidcraft-doc`, Auswahl `annotation dimension pmi tolerance drawing`: 595 bestanden, 0 Fehler, 2 ignoriert.
- `solidcraft-engine`, Auswahl `drawing_gdt annotation pmi step_metadata insert_step schema cmd::file:: export dimension`: 1727 bestanden, 0 Fehler, 4 ignoriert.
- xtask `assets`, `lists`, `layers`, `app-geometry`, `mesh-decisions`, `licences --check`, `ui-text-ids`, `ui-containers`, `skills`, `maths-copies`, `raw-files` und die beiden Skripte für `pending`: ohne Fehler.
- Von Hand gelöste Merge-Stellen gelesen: kein Fehler gefunden. Gegenüber dem hineingemergten main unterscheiden sich nur die 19 Dateien des PR.
