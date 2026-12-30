# Bericht zu PR 44207 (Issue 41195), für den PR-Manager

Commit `a283a6a4c553cfca7b22417879dadb0f032a7585`, direkt auf `aa5868778a1255e68cb73644588ac90afabc8f87` (Kopf vor dem Commit frisch geholt, unverändert). Nicht auf den PR-Zweig geschoben.

Alle neun Hinweise treffen zu. Die Texte des Bots waren nicht lesbar (403 auf `tangency-labs`), Grundlage sind die Kurzfassungen des PR-Managers.

1. 5092792015: Der Stummel wird an der Wand gemessen (`px_length_at` in `canvas.rs`).
2. 5092792023: `circle_frame_in` in `doc/hole_reference.rs` nimmt die Achsen der gedrehten Komponente, die Pfeile bleiben.
3. 5092792030, 5092792068 und 5092792077 (Hinweise 3, 8, 9): gleiche Ursache, ein Weg. `axis_now`, `coil_axis` und `base_now` bekommen das gehaltene Dokument übergeben.
4. 5092792039: `value_of` sucht die Art jetzt bei allen Eingaben der Features. Vorher schrieb ein Zug an einer einheitenlosen Eingabe eine Länge.
5. 5092792048: Nur getippte Achsen stellen den Parameter vor die Form. Achsen aus Modellbezügen behalten die alte Reihenfolge.
6. 5092792055: Die Grenzen zählen auch, wenn sie mit demselben Parameter wandern, der Torus bleibt offen.
7. 5092792062: Eine Wand, die sich nicht gleichmäßig mit dem Parameter bewegt, hat keinen Pfeil. Wird sie es erst im Zug, bleibt der letzte gültige Wert stehen.

## Geprüft

- `solidcraft-ui-egui`: 688 Tests bestanden, 0 gescheitert, 2 ignoriert (place_gizmo, hole, coil, cylinder, size_arrow, axis). Danach nur eine Testzeile für Clippy anders geschrieben, darauf 147 Tests mit "primitive" bestanden.
- `cad-geom` size_walls 7, `solidcraft-doc` hole_reference 4 bestanden.
- Clippy mit `-D warnings` und `--all-targets` für `cad-geom`, `solidcraft-doc`, `solidcraft-ui-egui` sauber, Format der geänderten Dateien sauber.
- `cargo xtask` lists, layers, app-geometry, mesh-decisions, ui-containers, ui-text-ids, maths-copies, raw-files bestanden.
- Neun neue Tests in `primitive_tests.rs`, jeder scheitert mit dem alten Code (wirklich gelaufen). Der ergänzte Fall in `size_walls.rs` ist nicht gegen den alten Code gelaufen.

## Nicht geprüft

- Volle Testreihe, wasm, die App selbst mit der Maus, Merge mit `main`.
- Bekannte Grenze, nicht Teil der Hinweise: Zeigt das Fenster einen Zylinder auf seiner Fläche mit gewählten Bezugskanten, liest `hole_refs::sync` die Abstände während des Zugs noch mit den gespeicherten Parametern. Das Ergebnis nach OK stimmt.
