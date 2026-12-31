# Korrektur für PR 40162: Free Move liest eine Fläche nach einem Schritt falsch

Commit `d85a08a5d17c44d16f84af6363adeaed3854ad31`, direkt auf dem PR-Kopf `ff621ea0f835d0a045f68f390c8f8a8476fb8193`. Erreichbar über `claude/wizardly-dijkstra-mupgxu`. Auf den PR-Zweig wurde nichts gepusht.

## Fehler und Korrektur

Eine gewählte Stelle enthält die bisherigen Schritte schon, das Modell nicht. `picked_frame` gab die Stelle einer Fläche unverändert weiter, deshalb konnte eine andere Fläche des bewegten Teils getroffen werden. Jetzt werden die Schritte vorher zurückgerechnet, wie es bei der geraden Kante schon geschieht. Runde Kanten waren an diesem Kopf nicht betroffen, sie gehen über ihre Nummer.

Geändert: `crates/ui-egui/src/dialogs_move/coordinates.rs`, Test in `dialogs_move_tests.rs` (`free_move_reads_a_face_where_the_steps_made_so_far_show_it`).

Test: Würfel 20 mm, um 20 mm angehoben, Unterseite gewählt. Erwartet (10, 10, 20), Z nach unten. Ohne die Korrektur liefert der PR-Kopf z = 40, mit ihr z = 20.

## Kommentar für den PR

> A face picked in Free Move on the part that moves was read in the wrong place once an earlier step had moved the part: for a 20 mm cube raised by 20 mm, picking the bottom face gave the top face at z = 40. The steps made so far are now undone before the face is read, so the frame lands on the bottom face at z = 20, and a test covers it.

## Gelaufen auf dem Commit

- `solidcraft-ui-egui`, alle Tests mit free_move, rotate, move_, align, pick_frame, round_pick oder coordinates im Namen: 499 bestanden, 0 rot, 1 ignoriert
- Clippy für `solidcraft-ui-egui` mit allen Targets, Warnungen als Fehler: sauber
- fmt, lists, layers, app-geometry: sauber

Nicht gelaufen: die übrigen Tests von `solidcraft-ui-egui` und andere Crates.

## Folgen für 45505

45505 ändert dieselbe Funktion. Kommt dieser Commit über main dorthin, gibt es Konflikte in `dialogs_move/coordinates.rs` und `dialogs_move_tests.rs`. Auflösung: in `coordinates.rs` die Fassung von 45505 behalten, sie enthält die Korrektur schon. In der Testdatei beide Tests behalten.
