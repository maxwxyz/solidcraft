# 44982: Notizen und Stand zur Übergabe

Der Code liegt als `pr-text/44982-stand.patch` daneben. Er setzt auf `7c82b5348f` auf (geprüft: `git apply --check` läuft durch):

    git apply pr-text/44982-stand.patch

Beide Dateien gehören nicht in den PR.

## Was geprüft ist und was nicht

- `cargo check -p solidcraft-doc`: läuft durch.
- `cargo check -p solidcraft-engine --lib`: ein Lauf mit Fehlern (Sichtbarkeit in `component_properties.rs`, `pick.body` als `Option`, ein Closure-Typ in `measured_mass.rs`). Alle gemeldeten Fehler sind bearbeitet, danach lief keine Prüfung mehr. Weitere Fehler aus späteren Compilerphasen sind möglich.
- `solidcraft-ui-egui`: noch nie kompiliert.
- Kein Test, kein clippy, kein xtask, kein `scripts/test-format-pending.sh` gelaufen. Die erwarteten Zahlen und Meldungen in den Tests sind von Hand hergeleitet oder aus dem Code gelesen, nicht beobachtet.
- 14145 selbst: kompiliert (doc, engine), Tests bisher ebenfalls nicht gelaufen. Fehler darin können hier nachwirken, bitte Folgecommits einmischen.

## Entwurf

- Ein Vektorwert wird als Ganzes festgehalten, seine Zahlen heißen in Ausdrücken `Balance.x/.y/.z`, `J.xx/.yy/.zz/.xy/.yz/.xz`, `.p1/.p2/.p3` (Hauptmomente, Trägheitsradien), `.xx/.yy/.xy` (Flächenmomente). Das weicht vom Feld `part` aus dem Issue ab, bitte im PR-Text sagen. Die Schreibweise passt zu PR 34713 (`mount.x`).
- Neue Wörter für `value`: `mass`, `surface_area`, `center_of_mass`, `center_of_volume`, `inertia`, `principal_moments`, `radii_of_gyration`, `second_moments_of_area`. `volume` jetzt auch von mehreren Körpern oder einer Komponente.
- Neue Art von `items`: `component` (`component`, `occurrence`; beides leer: das ganze Design). Mehrere Körper erlaubt.
- `about` nur bei `inertia`, ohne Angabe um den Schwerpunkt. Punkt, Achse, Kante, runde Fläche, Konstruktionspunkt und -achse gehen. Eckpunkt, Skizzenlinie und Komponentenursprung werden mit Grund abgelehnt, weil sie keinen dauerhaften Namen haben.
- Eine Rechnung: `component_properties.rs::measure_bodies` für Properties und festgehaltene Werte. `Scene.weighed` rechnet Werte derselben Körper je Aufruf nur einmal.
- Zeilen in `measurement.list` stehen in Koordinaten des Designs, Parameter in denen der gemessenen Komponente. Hat eine Komponente platzierte Unterkomponenten, sind nur Masse, Volumen und Oberfläche Parameter, weil Komponenten nach allen Schritten platziert werden.
- Materialänderungen zählen als Änderung (`MeasuredAs`, `Weights`, `weighs_otherwise`).

## Dateien

- `crates/engine/src/cmd/measured_mass.rs` (neu), `measurements.rs`, `component_properties.rs`, `schema/measurements.rs`, `schema/component.rs`
- `crates/doc/src/measurements.rs`, `eval.rs`, `expr.rs`, `params.rs`, `placement_reuse.rs`, `construct.rs`
- `crates/ui-egui/src/design_properties.rs` (Keep je Zeile, `properties:keep_<value>`), `kept_measurements.rs`, kleine Änderung in `dialogs_dense.rs`
- `crates/doc/src/format/pending/kept-mass-properties.rs`, `assets/locales/pending/44982-keep-properties.json`, `docs/kept-measurements.md`
- Tests: Ende von `markups_tests.rs` (alle Punkte aus "How to check"), `design_properties.rs`, `measurement_ui_tests.rs`

## Offen

- Karte für ausgewählte Körper kommt aus `inspect.measure`, ohne Trägheit und ohne Schwerpunkt mehrerer Körper. Diese Werte lassen sich dort nur über den Befehl festhalten.
- Textparameter (`text_params.rs`) lesen `.x/.y` nicht.
- `docs/mcp.md` und `skills/` auf Listen der Zeilenfelder prüfen; andere Tests, die `MeasurementPick` oder `TotalProperties` bauen, prüfen.
- PR-Text und Bilder.

## Handrechnung

62,8 g + 21,6 g = 84,4 g. Z = (62,8·5 + 21,6·15)/84,4 = 7,5592 mm. Ixx = 3516,67 + 411,3 + 1195,9 = 5123,87 g·mm². Oberer Block 20 mm hoch: 106 g, Z = 11,1132 mm.

## Bauen

`solidcore-kernel` braucht im Profil `ci` rund 6,7 GB, `cadmpeg_ir` rund 6,5 GB, `cargo check` der Engine rund 7 GB. Zwei davon zugleich beendet der Kernel hier wegen Speichermangel, also nacheinander bauen.

Das Testprogramm der Engine (`cargo test -p solidcraft-engine --lib`) passt auf einer Maschine mit 16 GB gar nicht in den Speicher (Abbruch bei 13,7 GB). Die normale Bibliothek baut mit

    --config 'profile.ci.package.solidcraft-engine.debug=false' --config 'profile.ci.package.solidcraft-engine.incremental=false' --config 'profile.ci.package.solidcraft-engine.codegen-units=256'

in unter 10 GB. `markups_tests.rs` läuft dann als eigenes Testprogramm in `crates/engine/tests/`, das die Datei mit `#[path]` einbindet. Nur lokal, nicht einchecken: `crate::tests` kommt aus `src/test_helpers.rs`, `TIMES_MEASURED` braucht vorübergehend eine öffentliche Funktion, `Session { path, ..Default::default() }` geht von außen nicht.

## Bekannte Fehler im Patch (nach den ersten Testläufen zu 14145)

- Den Befehl `parameters.set` gibt es nicht. In den Tests: `parameters.add` für neue, `parameters.change` für bestehende Parameter.
- Ein verlorener Messwert behielt eine alte Begründung, weil der Modellspeicher nur Werte vergleicht. Korrektur in `crates/doc/src/eval.rs` (`failed_input`) kommt mit dem nächsten Commit zu 14145.
