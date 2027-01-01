# Hinweise auf PR 44319

Commit: `1994c4ed71c75bfa0c8c6edca0acd29224cf66e9`, direkt auf `858cea9a2a0972d4b53438519cf3dadb86588fc2`. Er ist über den Sitzungszweig `claude/tender-lovelace-yp6yly` erreichbar. Nichts auf den PR-Zweig gepusht, `main` nicht gemergt, nichts auf GitHub geschrieben.

| Hinweis | Nachgestellt | Korrektur |
|---|---|---|
| 5103400921, Stelle auf einer gedrehten Fläche | ja, ab mehr als 90° springt die Wahl auf die Gegenseite | Die Wahl speichert zusätzlich, wo sie auf der Fläche liegt (`own`, zwei Zahlen von 0 bis 1). Das entscheidet vor Richtung und Abstand. |
| 5103400906, Kreuzung zweier geschlossener Kurven | ja, bei gemeinsamem Verschieben um mehr als den halben Abstand | Wie oben, mit der Lage auf beiden Kurven. Jede Kurve entscheidet für sich; widersprechen sie sich, zählt wie bisher der Abstand. |
| 5103400899, nur der Name geändert | ja | Der Name gehört nicht mehr zum Vergleich der Auswahl in `dialogs.rs`. |
| 5103400890, Abbruch kommt nicht an | ja, der Test schlägt ohne die Korrektur fehl | Die Abfrage läuft unter `crate::watch::under_stop`, wie `face_feet`. |

Entwürfe ohne `own` werden gelesen wie bisher. Die Formatdateien in `crates/doc/src/format/pending/` beschreiben das neue Feld.

`crates/doc/src/sketch_point_users.rs` gibt es auf diesem Stand nicht, es war nichts einzutragen.

## Was lief

- Gegenprobe: Die neuen Tests in `cad-geom`, in `kernel-solidcore` und in der Oberfläche schlagen ohne die Korrektur fehl. Die zwei neuen Engine-Tests liefen nur mit Korrektur.
- Clippy mit `-D warnings`: `cad-geom`, `cad-values`, `solidcore-kernel` und `solidcore-ops` mit `--all-targets`; `solidcraft-doc`, `solidcraft-kernel-solidcore`, `solidcraft-engine` und `solidcraft-ui-egui` mit Bibliothek, Beispielen und Integrationstests. Dazu jedes Testmodul in Engine und Oberfläche, je Crate in drei Teilen. `items_after_test_module` erscheint dabei nur durch das Aufteilen und nur in Dateien, die nicht geändert sind.
- `cad-geom` und `cad-values`: 1073 bestanden, 1 übersprungen. `solidcore-ops`, `curve_meet`: 3 bestanden. `solidcore-kernel`, `query`: 729 bestanden.
- `solidcraft-kernel-solidcore`, alle Modultests: 3031 bestanden, 21 übersprungen, 3 fehlgeschlagen. Alle drei stehen in `tests/KNOWN_FAILING_TESTS`.
- `solidcraft-doc`, alle Modultests: 3434 bestanden, 41 übersprungen.
- `solidcraft-engine`, alle Integrationstests: 3768 bestanden, 10 übersprungen, 9 fehlgeschlagen (`sheet_3d_first`, in `tests/KNOWN_FAILING_TESTS`).
- `solidcraft-engine`, Modultests zu Schemas, Konstruktion und Einheiten: 176 bestanden.
- `solidcraft-ui-egui`, Modultests zu Auswahl, Dialogen, Punkten, Sprachdateien und Einstellungen: 2056 bestanden, 3 übersprungen, 1 fehlgeschlagen (unten).
- `cargo xtask fmt --check`, `lists`, `layers`, `app-geometry`, `mesh-decisions`, `i18n --check --no-registry` und `scripts/test-format-pending.sh`: bestanden.

## Listen mit Schema-Schlüsseln und Längenfeldern

Auf diesem Stand ist dort nichts rot, `every_length_and_point_field_is_listed`, `units_recipes_*` und `schemas_and_the_key_check_agree` bestehen. Das neue Feld fehlte zuerst in der Liste des Punktdialogs (`crates/ui-egui/src/dialogs/point_on_face.rs`); der Test `command_registry_requires_classified_tool_modes_and_inputs` hat das gezeigt, es ist behoben.

## Fehlschlag, der nicht aus dieser Änderung kommt

`prefs::tests::stand_up_memory_reopens_changed_files_and_can_be_disabled_or_forgotten` schlägt auch auf `858cea9a2a` ohne den Commit fehl. Ursache: Der Importspeicher wird nur genutzt, wenn die Tests der Engine im selben Aufruf gebaut werden. Issue-Text, schon vorhanden: `pr-text/issue-stand-up-test-alone.md`.

## Was nicht lief

- `cargo xtask ci` als Ganzes, der Bau für wasm32, macOS, Windows, neue Bildschirmfotos.
- Der volle Testbau von Engine und Oberfläche in einem Stück: braucht mehr als die 15 GB dieser Maschine. Ersatz sind die drei Teile je Crate.

## Bekannte Grenze

Wird eine geschlossene Kurve weit verschoben und zugleich ihr Startpunkt stark versetzt, widersprechen sich die gespeicherten Werte. Dann zählt wie bisher die nächstgelegene Stelle.

## Zugrichtung der Entformschräge bei verschobenem Körper

Der Verdacht trifft zu. OK ohne Änderung in Edit Feature verändert den Körper von 23475,07 auf 24787,40 mm³. Gelaufen ist der Test auf dem PR-Kopf; dessen Code für die Entformschräge ist derselbe wie auf `main` bei `47f7f0b92c771f362f7842a3f3c0957674cfe95d`, das darin enthalten ist. Release 0.79.0 habe ich nicht probiert. Issue-Text: `pr-text/issue-draft-pull-direction-moved-body.md`.

## Antworten je Thread

- 5103400921: The choice now also saves where it is on the face, so it stays on its side when the wall turns by more than a right angle; a test turns the elliptic post through 89°, 91°, 180° and 270°.
- 5103400906: The choice now also saves how far along each curve it is, so closed curves moved together keep it; a test moves your two ellipses together by less and by more than half the distance between the crossings.
- 5103400899: The name no longer counts as a pick, so renaming keeps the crossing; the test renames the point and checks its place.
- 5103400890: The query now runs under the job's stop, like `face_feet`, and a test checks that it stops.
