# PR 44413 (#36495): die sechs Bot-Hinweise

Commit: `371b1af5b63a7a57f45dccd75cdf46472ab4eb15`, direkt auf `3a97f5bc9cb01c850d2d55c7dd72fc1fe98b8d5c`. Alle sechs treffen zu und sind behoben.

1. **5096315647, eval.rs (Lage der Skizzen): behoben.** Der allgemeine Teil lässt die Komponente des Features aus, weil er in deren eigenem Rahmen rechnet. Hier ist der Rahmen aber der der ersten Skizze. `web_sketches` nimmt jetzt für jede weitere Skizze einer anderen Komponente ihre Lage im Rahmen der ersten direkt in den Hash auf, auch für Muster und Spiegelungen eines Webs. Test `a_web_whose_first_sketch_moves_leaves_the_walls_of_the_others`.
2. **5096315654, edit.rs (Namen nach Wegfall von A): behoben.** Verliert ein Web aus mehreren Skizzen seine erste, übernimmt keine andere deren Namen. Die erste verbleibende gibt die Ebene, ihre Kurven bleiben unter ihrer Nummer in `other_sketches`. Dazu ein zweiter Fall derselben Art: Die Nummer einer entfernten Skizze konnte in einem späteren Schritt an eine neue gehen. `last_sketch_number` hält die höchste vergebene Nummer fest und wird nur gespeichert, wenn die verbleibenden sie nicht zeigen. Tests `no_sketch_of_an_edited_web_takes_the_names_of_one_taken_out` und `a_pick_on_a_wall_taken_out_of_a_web_finds_none_of_the_others`.
3. **5096315659, features_more.rs (ohne `sketch`): behoben.** Die Skizze der ersten genannten Kurve ist die eigene. Eine Kurve ohne Skizzenangabe meint weiter die aktive, sonst die letzte Skizze. Test `a_web_without_a_sketch_named_goes_by_its_first_curve`.
4. **5096315662, open_saved_model.rs (Meldung): behoben.** Fehlt `web_sketch_records`, meldet das Öffnen jetzt, dass das gespeicherte Modell älter ist und neu aufgebaut wurde. Verglichen wird weiter nicht: Die ältere Version hat nur die Wände der ersten Skizze gebaut, ein Vergleich würde diesen falschen Stand behalten. Geprüft in `a_web_of_several_sketches_is_marked_in_the_saved_model`.
5. **5096315670, solid.web.md: behoben.** Der Text nennt jetzt die Regel des Codes: Normal nimmt die Seite, auf der mehr von der Linie auf das Teil trifft, In plane die nähere. Nur bei Gleichstand oder ohne Teil entscheidet die erste Skizze.
6. **5096315676, plane_geom.rs (Toleranz): behoben.** Der Abstand gilt jetzt fest bis 1e-6 mm. Dazu kommen nur der Weg, den der gemessene Winkel zwischen den Ursprüngen ausmacht, und die Rundung der Koordinaten. Test in `planes_lie_together_whichever_way_they_face`: 0,5 mm Abstand bei 1 000 000 mm Versatz ist eine andere Ebene.

## Prüfung

- Punkt 1 und 2: Dieselben Tests fallen mit dem alten Verhalten durch und bestehen mit dem neuen.
- `solidcraft-doc`: `web_sketches` 5, `feature_walk` 17 bestanden. `solidcraft-engine` (Bibliothek, Namen mit web, rib, features_more): 580 bestanden, 1 übersprungen. `cad-geom` `planes_lie`: bestanden.
- Clippy `-D warnings --all-targets` für `cad-geom`, `solidcraft-doc`, `solidcraft-engine`: ohne Befund. `scripts/test-format-pending.sh`: bestanden.
- Nicht neu gebaut: `solidcraft-ui-egui` und `solidcraft-io` (dort ist keine Zeile geändert), Integrationstests der Engine.

## Zum Übernehmen

Der Commit hängt am Sitzungszweig `claude/wizardly-dijkstra-mupgxu` als zweiter Elternteil eines Merges, der dessen Dateien nicht verändert. Auf `claude/web-from-several-sketches` lässt er sich als Fast-Forward übernehmen. `pr-text/36495.md` ist angepasst.

Dabei gefunden, nicht aus diesem PR: `pr-text/issue-rib-new-body-moved-component.md`.
