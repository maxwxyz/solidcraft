# Hinweise auf PR 44319: Zwischenstand, nicht fertig

`pr-text/44319-stand.patch` gehört auf `858cea9a2a0972d4b53438519cf3dadb86588fc2` (`git apply`). Noch kein Commit. Nichts auf den PR-Zweig gepusht, `main` nicht gemergt, nichts auf GitHub geschrieben.

Die Korrekturen zu den drei schweren Hinweisen und zu 5103400890 (Abbruch) sind geschrieben, je mit Test.

## Was lief

- Die drei schweren Hinweise sind am Code nachgestellt.
- `cad-geom`, Tests `curve_meet`: 11 bestanden. Die zwei neuen Tests schlagen ohne die Korrektur fehl.
- `solidcore-kernel`, `query::face_feet` und `query::curve_meets`: 10 bestanden. `solidcore-ops`, `curve_meet`: bestanden.
- Abbruchtest in `kernel-solidcore`: schlägt ohne die Korrektur fehl.

## Was noch fehlt

- Abbruchtest mit der Korrektur.
- Engine: `unit::construct_tests` und die übrigen Integrationstests.
- Oberfläche: `preselect_tests`, mit und ohne die Korrektur in `dialogs.rs`.
- Clippy mit `--all-targets` für `cad-geom`, `cad-values`, `solidcore-kernel`, `solidcore-ops`, `solidcraft-doc`, `solidcraft-kernel-solidcore`, `solidcraft-engine` und `solidcraft-ui-egui`, dazu alle Testmodule.
- `cargo xtask fmt --check`, `app-geometry`, `layers`, `lists`, `scripts/test-format-pending.sh`.
- Ein Commit direkt auf `858cea9a2a`, der endgültige Bericht und je Thread ein englischer Antwortsatz.

## Bekannte Grenze

Wird eine geschlossene Kurve weit verschoben und zugleich ihr Startpunkt um etwa eine halbe Umdrehung versetzt, widersprechen sich die gespeicherten Werte. Dann wird die nächstgelegene Stelle genommen.
