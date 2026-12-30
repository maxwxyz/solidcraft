# PR 44573 (#39151): sechs Bot-Hinweise

Grundlage ist der PR-Kopf `05f7c9251ea7d3c4f36b0fd350086b5d37c20b62`.

Commit: `e4ab45ec47f54233a4e304adfce337c48abb4072`, ein Commit direkt darauf, main nicht gemergt. Er liegt nur auf dem Sitzungszweig `claude/charming-heisenberg-6ulbua`, der PR-Zweig `claude/commands-ask-for-input` ist unverändert.

## Die Hinweise

1. **5097110068, Toleranz: trifft zu, behoben.** Das Feld wird mit `length_input::eval` und `Kind::Length` ausgewertet, danach kommt die Prüfung des Bereichs. `cmp_tol`, `cmp_tol * 2`, `0.05 in` und `0.25` gehen, `20 mm`, `1 in` und `0` geben weiter den Bereichsfehler. Ein unbekannter Name wird jetzt beim Namen genannt, statt als Bereichsfehler zu erscheinen.
2. **5097110078, Ergebnis nach `explode.show`: trifft zu, behoben.** Das Ergebnis und eine laufende Prüfung sind jetzt an die gezeigten Lagen gebunden: Explosionsansicht, noch nicht erfasste Verschiebungen, Ziehen und gezeigte Bewegung. Ändert sich eine davon, geht beides weg.
3. **5097110087, Cancel und Schließen: trifft zu, behoben.** Jeder Vergleich hat ein eigenes Stoppzeichen. Cancel, ein neues Compute und das Schließen des Fensters halten ihn an, das gemeinsame Zeichen des Entwurfs bleibt unberührt.
4. **5097110093, Browser: trifft zu, nicht behoben.** Der Browser-Worker gibt über `BrowserAheadHost::submit_ahead` nur ein ausgewertetes Modell zurück (`Evaluated`), keine Antworten von Befehlen. Für `inspect.compare` müsste sein Protokoll um Befehl und Antwort wachsen, das ist mehr als wenig Code. Interference und Socket Reach rechnen im Browser aus demselben Grund im Fensterfaden, `apply_off_thread` gibt es nur auf dem Desktop. Compare Bodies verhält sich also wie die anderen Inspect-Fenster. Sinnvoll wäre eine gemeinsame Lösung für alle drei.
5. **5097110099, Parameters-Fenster: trifft zu, behoben.** Move Parameter und Import Parameters öffnen es nur, wenn es nicht schon offen ist. Entwürfe und das, was Cancel zurücknimmt, bleiben.
6. **5097110104, Kurven einer anderen Skizze: trifft zu, behoben.** Die Korrektur sitzt in `selected_curves` der Skizzenpalette. Kurven, die eine andere Skizze nennen, zählen dort nicht mehr. Das gilt damit für alle Funktionen der Palette, nicht nur für Infinite Line. Eine Kurve ohne Angabe der Skizze zählt weiter zur offenen.

## Was lief

- Fenstertests zu Compare Bodies, Parameters, Skizzenpalette, Kontextmenü, Interference, Socket Reach, den Dialogen und zu Befehlen ohne Eingabe: 482 bestanden, 0 Fehler. Die übrigen Testdateien des Fensters waren für den Bau ausgelagert, weil der Speicher für alle nicht reicht.
- Gegenprobe: Mit den Tests dieses Commits, aber ohne die fünf Korrekturen, scheitern genau die fünf zugehörigen Tests, jeder an der Stelle, die sein Punkt beschreibt.
- Clippy mit `-D warnings` für `solidcraft-ui-egui` (Bibliothek ohne Tests): ohne Befund.
- rustfmt für die geänderten Dateien, `cargo xtask lists`, `layers`, `ui-containers`, `maths-copies`, `mesh-decisions` und `assets`: ohne Befund.

Nicht gelaufen: die ganze Fenstersuite, Clippy mit Tests, `cargo xtask i18n` und der wasm-Bau. Neue Texte gibt es keine.

„Test change:“ ist nicht nötig, kein vorhandener Test bekam einen anderen erwarteten Wert.

## Überholte Sätze der Beschreibung

Verglichen mit `pr-text/39151.md` auf `claude/fervent-ride-nfscau`. Die Beschreibung auf GitHub kann ich nicht lesen.

- Punkt „Compute“, letzte zwei Sätze ersetzen durch: `It runs beside the window, and Cancel or closing the window stops it. In the browser it runs in the page, as Interference does. The tolerance takes a number, a unit, a parameter or an expression. A result goes when the bodies, the tolerance, the design or the shown positions of the components change.`
- Tabelle, Zeile „Move Parameter, Import Parameters“: `the parameters window, which does both; Import asks for the file at once. A window that is open stays as it is, with what is typed in it`
- Tabelle, Zeile „Infinite Line“: `switches the selected lines of the open sketch, or asks for them`
- Unter „Automatic tests“ ergänzen: `After the review: 482 window tests around these commands passed, among them new ones for a parameter as the tolerance, components shown elsewhere, stopping a comparison, an open parameters window and a line of another sketch.` Die Zahl 13523 gilt weiter nur für `05f7c9251e`.
- „Integration status“: `One commit.` wird `Two commits.`

## Konflikt

Eine Probe mit main `352d0099b9` (30.12.2026) zeigt einen Konflikt in `crates/ui-egui/src/dialogs_assembly.rs`. Er besteht schon am PR-Kopf ohne diesen Commit. Aufgelöst ist er nicht.
