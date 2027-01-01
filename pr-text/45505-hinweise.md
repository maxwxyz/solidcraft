# Hinweise zu PR 45505

Commit `1173f41d659b57574b40260e964e78776d44f0a7`, direkt auf `c6255a4c7695417d55d74fa3520b3301b751a05f`, ohne main. Erreichbar über `claude/wizardly-dijkstra-mupgxu`. Auf den PR-Zweig wurde nichts gepusht, auf GitHub nichts geschrieben.

Alle drei Hinweise treffen zu und sind behoben. Jeder neue Test war auf `c6255a4c76` rot.

## 5112017819, `selection.rs`: Skizzenkreise in Align

Richtig, und durch meine Änderung entstanden. Mit Match frames nahmen From und To für Körper keinen Skizzenkreis mehr. Jetzt gelten Kreis, Bogen und Ellipse wieder als ihr Mittelpunkt. Linie und Spline haben keinen und bleiben abgelehnt. Für Komponenten bleibt es wie in main: keine Skizzenkurve.

Test: `frames_take_a_sketch_circle_as_its_centre_for_bodies`.

> Fixed in `1173f41d65`: From and To for bodies take a sketch circle, arc or ellipse as its centre again, and only curves without a centre, such as lines and splines, are refused.

## 5112017812, `dialogs_move/coordinates.rs`: gleichnamige Konstruktionselemente

Richtig. Für Free Move war es neu, Align und Joint hatten den Fehler schon in main. Ebene, Achse und Punkt werden jetzt über die gewählte Feature-ID gelesen, für alle drei Fenster an einer Stelle. An den Befehl geht weiter der Name. Nur wenn ein zweites Element derselben Komponente so heißt, geht die ID mit. Die Engine nimmt diese Form schon an, sie wurde nicht geändert.

Test: `a_frame_is_the_picked_one_of_construction_features_of_one_name` (zwei Ebenen, zwei Achsen, zwei Punkte gleichen Namens und eine gleichnamige Ebene in einer verschobenen Komponente, geprüft in Free Move, Align und Joint).

> Fixed in `1173f41d65`: a construction plane, axis or point is now found by the feature that was picked, for Free Move, Align and Joint alike, and the command names it by its id where another feature of the same component shares the name.

## 5112017805, `dialogs_assembly.rs`: Marker neben dem Teil

Richtig. Bei einer nicht übernommenen Verschiebung von 25 mm lag der Marker 25 mm neben dem Teil. Er rechnet jetzt von der gezeigten Lage zur gezeigten Lage der Vorschau. Nur der Marker war betroffen, nicht der Joint.

Test: `a_frame_marker_follows_a_part_whose_move_is_not_captured` (Komponente und benannter Joint Origin, mit und ohne nicht übernommene Verschiebung).

> Fixed in `1173f41d65`: the marker of a component or a joint origin now goes from where the part is shown to where the preview shows it, so it stays on a part whose move was not captured.

## „Quick compile" rot

Es fehlt nur die Landung von 40498. In 45505 ist dafür nichts zu ändern.

- `c6255a4c76` allein übersetzt.
- `c6255a4c76` mit main `61f7bf0e9a` übersetzt nicht: In `crates/doc/src/sketch_point_users.rs`, Zeile 112, fehlt der Fall `AlignFrame::ConstructionPoint`. `solidcraft-doc` hat nur diesen einen Fehler. Die Datei gibt es auf `c6255a4c76` nicht, ohne main lässt es sich dort also nicht beheben.
- main `61f7bf0e9a` mit dem heutigen Kopf von 40498 (`5a1ce3527dc16806eeaa7201ebb0cd0d429885eb`, enthält den Fall) und dann diesem Commit übersetzt: `solidcraft-ui-egui` und die App mit allen Targets, Tests eingeschlossen. Auch der Umzug von `solidcraft_engine_app` in die Tests stört nicht.

Beim Merge von main nach der Landung von 40498 gibt es einen Konflikt in `crates/ui-egui/src/dialogs_all_tests.rs`, in der Liste `EXCEPTIONS`. Auflösung: die Seite von 45505 mit 32 Einträgen. Für die Bauprobe habe ich es so gelöst. Die Tests liefen auf diesem gemischten Stand nicht, `fields_of_one_purpose_take_the_same_picks` sollte dort einmal laufen.

## Gelaufen auf dem Commit

- `solidcraft-ui-egui`, alle Tests: 14146 bestanden, 0 rot, 61 ignoriert
- Clippy für `solidcraft-ui-egui` mit allen Targets, Warnungen als Fehler: sauber
- wasm32, fmt, lists, layers, app-geometry, mesh-decisions, ui-containers, ui-modules, skills, assets, icons, i18n, licences, format-pending: sauber

Nicht neu gelaufen: Tests von `solidcraft-engine` und `solidcraft-doc`. Der Commit ändert nur `crates/ui-egui`.

`pr-text/39314.md` ist auf diesen Commit nachgeführt.
