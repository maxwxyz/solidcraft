# Stand zu 39179

Es fehlen noch die Engine-Tests (mit den neuen Tests des PR in `drawing_gdt_tests.rs`) und die Oberflächentests, beide bauen gerade auf `7044b37e2abdfebc11af0b3035ef35757694eae8`; der neue Kopf `7446c1f6e694e96c162274433ed66bf6690d7990` ist noch nicht gelesen.

Bisher auf `7044b37e2a`, ohne Änderung am Code:

- `cargo fmt --all --check`: sauber.
- Clippy `--all-targets -- -D warnings` für `solidcraft-sketch`, `-io`, `-doc`, `-engine`, `-ui-egui`: sauber.
- `solidcraft-sketch` vollständig: 1002 bestanden, 0 Fehler, 15 ignoriert.
- `solidcraft-io`, Auswahl `pmi step`: 29 bestanden, 0 Fehler, 1 ignoriert.
- `solidcraft-doc`, Auswahl `annotation dimension pmi tolerance drawing`: 595 bestanden, 0 Fehler, 2 ignoriert.
- xtask `assets`, `lists`, `layers`, `app-geometry`, `mesh-decisions`, `licences --check`, `ui-text-ids`, `ui-containers`, `skills`, `maths-copies`, `raw-files` und die beiden Skripte für `pending`: ohne Fehler.
- Von Hand gelöste Merge-Stellen gelesen: kein Fehler gefunden. Gegenüber dem hineingemergten main unterscheiden sich nur die 19 Dateien des PR.
