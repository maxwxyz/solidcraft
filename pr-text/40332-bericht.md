# Bericht zu 40332 (Entwurf 45455)

Commit für den PR-Zweig: `c7a5c1086afc3de9589864ae102ee53295e94afa`, direkt auf 242384ee72. **Nicht 79c4aae43f nehmen:** Dort zeigt die Meldungsliste noch `-`, der volle Lauf hat das gefunden. Der Unterschied betrifft nur `messages.rs`.

## Stand je Punkt

1. Meldungen: erledigt. Das Zeichen kommt nach der Übersetzung, für Statuszeile, Meldungsliste, Dialoge, Zeitachse und Rendern. Befehlsprotokoll, `ui.inspect`, `ui.messages`, `ui.operations` und kopierte Meldungen behalten `-`.
2. Zeichnungspanels und Gelenkdynamik: erledigt. `drawing_settings.rs` zeigt keine negativen Zahlen und blieb unverändert.
3. Zahlenfeld und Schieberwert mit Tastaturfokus: erledigt, ohne Änderung an egui. Der gemalte Text wird nach dem Zeichnen ersetzt, der Text im Feld behält `-`.
4. Prüfung nach jedem Bild: läuft in allen Szenarien, die Ausnahmeliste ist leer. Ein Probelauf über alle Unit-Tests fand fünf weitere Stellen, sie sind behoben. Nur zwei Rohtextansichten mit JSON zeigen noch `-`; sie kommen in keinem Szenario vor.
5. Szenario: `negative_side_of_the_origin.json`.
6. Nachweis: Der Test `the_minus_sign_stays_out_of_the_design_exports_and_replies` vergleicht Entwurf, Parametertabelle als CSV und JSON, ein OBJ-Modell und zwei JSON-Antworten vor und nach dem Anzeigen.

## Tests

Die Tabelle mit Commit und Ergebnis steht in `40332.md`. Kein Testmodul wurde ausgelassen.

- Auf c7a5c1086a: Szenarien 222 bestanden. Unit-Tests von `ui-egui` 12808 bestanden, 3 gescheitert mit der Meldung „0 MiB available“, weil Compiler parallel liefen. Ein durchgehend grüner Volllauf auf diesem Commit liegt also nicht vor; die drei bestanden danach in drei Wiederholungen.
- Auf 79c4aae43f: alle übrigen Prüfungen grün, von den Unit-Tests scheiterte nur der neue Meldungstest.
- Clippy für `ui-egui` läuft auf c7a5c1086a noch einmal. Der erste Versuch dort wurde wegen Speichermangels beendet; auf 79c4aae43f war es sauber.

## Grenzen und offene Punkte

- Ein Name ohne Anführungszeichen in einer Meldung, etwa `Rib -5`, ist von einer Zahl nicht zu unterscheiden und wird als `Rib −5` gemalt.
- Beim Zusammenführen mit main gibt es in `panels.rs` bei den Toleranzzeilen voraussichtlich einen kleinen Konflikt. Dort den Code von main behalten und `text_row` durch `value_text_row` ersetzen. In `note.rs` auf main steht eine weitere Winkelzeile, die dieselbe Umstellung braucht.
- Die Vorher-Bilder fehlen noch, siehe `40332-vorher/`. Der Bau von v0.78.0 diente nur ihnen und ist abgebrochen.
