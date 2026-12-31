# Hinweise auf PR 44644 (#39321)

Commit: `dec23722f255b2c614138ee4b5c1d191070c30c4`, direkt auf `26b71da54d3978d76e317dffea7ebf374f59dc5b`. Nur auf dem Sitzungszweig, nicht auf den PR-Zweig gepusht; `main` nicht gemergt; nichts auf GitHub geschrieben. Der Commit wartet, bis ein Maintainer um einen Push bittet.

| Hinweis | Ergebnis | Test |
|---|---|---|
| 5100374298 verschwundene Fläche | Trifft zu. Bearbeiten nahm die Fläche, die am alten Punkt lag. Jetzt bleibt das Feld leer, wenn die Fläche weg ist, und OK wartet auf eine neue. | `an_edit_never_replaces_a_lost_face_with_the_one_beside_it` |
| 5100374290 neue Linie umgedreht | Trifft zu. Die alte Laufrichtung gilt nur noch für dieselbe Linie. | `a_new_direction_does_not_take_the_way_of_the_one_before` |
| 5100374279 Follow the model bei Revolve | Trifft zu. Ausgeschaltet endet Revolve jetzt in der Ebene, die die Fläche gerade hat. | `follow_the_model_off_lets_go_of_the_face_a_revolve_ends_in` |
| 5100374233 Kopie folgt der Achse des Originals | Trifft zu. Eine mitkopierte Konstruktionsachse wird umgehängt. | `a_pattern_copied_with_its_axis_follows_the_copied_axis` |
| 5100374244 Einfügen in eine andere Komponente | Trifft zu. Die Kopie folgt der zurückgelassenen Fläche von ihrem neuen Platz aus. Der ältere gleiche Fall bei Mirror und Konstruktionsebene ist mit behoben. | `a_draft_pasted_into_another_component_follows_the_face_left_behind` |
| 5100374249, 5100374258 Entformschräge eines verschobenen Körpers | Treffen zu. Ein in seiner Komponente verschobener Körper folgt der Fläche; wo das nicht geht, sagt es die Antwort. | `a_draft_of_a_body_moved_in_its_component_follows_the_face`, `a_draft_that_cannot_follow_the_face_says_so` |
| 5100374268 Fläche rechtwinklig zur Achse | Verhalten ist so gewollt und bleibt. Der Tooltip sagt es jetzt (8 Sprachen). | `cargo xtask lists`, `i18n` |
| 5100374319 Handbuch | Trifft zu. `features.md` und `feature-patterns.md` nennen die Voreinstellung. | Text |
| 5100374309 Voreinstellung | Nicht geändert, das entscheiden die Maintainer. | keiner |
| 5100374228 | War schon erledigt. | keiner |

Zusätzlich behoben, schon auf dem Kopf `26b71da54d` rot und bei der vollen Prüfung gefunden:

- `unit::schema::split::tests::schemas_and_the_key_check_agree` und `unit::schema::surface_ruled::tests::schemas_and_the_key_check_agree`: In den geprüften Listen fehlte der neue Parameter `direction_ref`.
- `schema::tests::every_length_and_point_field_is_listed`: `tests/units/length_fields.txt` kannte die neuen Felder nicht. Die Liste ist mit der dafür vorgesehenen Funktion des Tests erneuert; alle neuen Zeilen gehören zu Parametern, die dieser PR einführt. In `tests/units/recipes/solid.draft.json` heißen deshalb fünf Felder anders, Werte sind unverändert.

`edit_feature_ok_keeps_a_revolves_face_to_object` prüft jetzt auch den Körper der gesendeten Fläche. Vorher wurde nur der Punkt gesendet, und der liegt bei zwei sich berührenden Körpern auf zwei Flächen.

## Was lief

- Gegenprobe: Alle sieben neuen Tests schlagen ohne die Korrekturen fehl (Engine 4, Oberfläche 3).
- `solidcraft-engine`, alle 3831 Integrationstests: 3792 bestanden, 10 übersprungen, 29 fehlgeschlagen. Davon stehen 9 (`sheet_3d_first`) in `tests/KNOWN_FAILING_TESTS`. 18 brachen ab, weil ein Bau nebenan den Speicher belegte, und bestehen allein. 2 sind die Schematests oben und bestehen nach der Korrektur.
- Danach Integrationstests zu `model_axis` und den Schemaschlüsseln: 156 bestanden.
- `solidcraft-engine`, Modultests zu Koordinaten, Zwischenablage, Entformschräge, Mustern, Verschieben, Revolve und Schemas: 1100 bestanden, 1 übersprungen, 1 fehlgeschlagen (die Feldliste oben). Danach alle `schema::tests` und die Tests zu Einheiten auf dem endgültigen Commit: 90 bestanden.
- `solidcraft-ui-egui`, Modultests zu Auswahl, Dialogen, Follow the model, Revolve, Entformschräge und Sprachdateien: 1980 bestanden, 3 übersprungen, 3 fehlgeschlagen. Zwei waren neue Tests mit einer Achse, die nicht in der Skizzenebene lag, der dritte der oben genannte. Nach der Berichtigung `round_pick` und `revolve_manipulator`: 42 bestanden.
- Clippy mit `-D warnings`: `solidcraft-doc`, `solidcraft-engine` und `solidcraft-ui-egui` mit Bibliothek, Beispielen und Integrationstests (vor den letzten Teständerungen); dazu jedes Testmodul in Engine und Oberfläche, je Crate in drei Teilen. `items_after_test_module` erscheint dabei nur durch das Aufteilen und nur in Dateien, die nicht geändert sind.
- `cargo xtask fmt --check`, `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `i18n --check --no-registry` und `scripts/test-format-pending.sh`: bestanden.

## Was nicht lief

- `cargo xtask ci` als Ganzes, der Bau für wasm32, macOS, Windows.
- Der ungekürzte Testbau von Engine und Oberfläche in einem Stück: braucht mehr als 15 GB. Ersatz sind die drei Teile oben.
- Neue Bildschirmfotos. Sichtbar geändert ist nur der Tooltip und das leere Feld bei einer verschwundenen Fläche.

## Verdacht, nicht geprüft, nicht aus dieser Änderung

`draft_plane::pull_now` gibt die Zugrichtung in den Koordinaten des Körpers mit der Entformschräge zurück; `dialogs.rs` bildet sie beim Bearbeiten mit dem Rahmen der Komponente ab. Bei einem in seiner Komponente verschobenen Körper könnte der Dialog die Richtung falsch anzeigen.
