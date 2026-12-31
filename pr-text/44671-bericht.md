# Bericht 44671 (#36919), zweite Runde

Code-Stand: `87455a84264a49e1bf03d047f5068c441c71ac8c`, zwei Commits auf `123947dc26`. main ist nicht gemergt, der PR-Zweig nicht angefasst, auf GitHub nichts geschrieben.

- `3ae89dcee7`: Ein Strahl lädt nur die gespeicherten Körper, die er treffen kann.
- `87455a8426`: Auswahl durch einen Schnitt, verglichen mit dem voll geöffneten Entwurf.

## Empfehlung

**Nur die geteilten Körper der Historie als PR bringen, das Ansehen zurückstellen.**

- Das Ansehen spart beim Öffnen in keinem der fünf gemessenen Entwürfe Zeit oder Speicher. Beim dichten Einzelkörper ist es 13 Prozent langsamer und braucht 51 MB mehr.
- Die geteilten Körper sparen bei jedem Öffnen, ohne neue Befehle und Menüs: 26 Prozent beim Teil mit 600 Körpern (2.399 auf 1.771 MB), 46 Prozent bei `bench-agent`. Entwürfe ohne nennenswerte Historie gewinnen nichts.
- Umfang: Die geteilten Körper sind Commit `0c8dcd7b51` (46 Dateien, +389/-153) und die Testanpassung `2c9102e919`. Der ganze Zweig hat 79 Dateien, +2190/-264.
- Der Commit lässt sich nicht ohne Weiteres herauslösen: Auf der Basis gibt es einen Konflikt in `apps/solidcraft-cli/src/lib.rs`. Allein gebaut und getestet habe ich ihn nicht.

Damit sich das Ansehen lohnt, müssten zwei Dinge dazukommen: die Darstellung mit in der Datei speichern und eine Form erst bei der ersten Benutzung prüfen statt beim Öffnen. Heute wird jede Form beim Öffnen einmal dekodiert und danach neu vernetzt. Das ist eine Änderung am Dateiformat und keine Vereinfachung des jetzigen Stands.

Soll 44671 trotzdem als Ganzes auf Ready gehen, ist der PR-Text dafür fertig und nennt das Ergebnis offen.

## 1. Prüfung 2 des Issues

Zwei neue Tests, beide bestanden:

- **Engine**, `picks_through_a_section_and_their_references_are_those_of_the_design_opened_in_full`: Ein gespeicherter Entwurf wird wirklich zum Ansehen und voll geöffnet. Bohrung, Rand und eine Taschenecke werden per Strahl durch einen Schnitt gewählt. Durchmesser, Lage und gespeicherte Referenz sind gleich. Nach der Änderung auf 12 mm wird die Bohrung wiedergefunden. Nach dem Unterdrücken der Bohrung werden Fläche, Rand und der Konstruktionspunkt am Rand als verloren gemeldet, obwohl 12 mm daneben eine gleiche Bohrung steht.
- **Fenster, kopflos**, `clicks_through_a_section_select_the_same_in_a_design_open_for_viewing`: dieselbe Auswahl mit Mausklicks. Fenstertests können ein gespeichertes Modell nicht übernehmen, deshalb geht der Test über „Back to Viewing“ in die Ansicht.

Die Erwartungswerte sind aus den Maßen abgeleitet.

**Dabei gefunden und behoben:** `view.pick` lud die exakte Geometrie aller Körper statt nur der möglichen Treffer. Klicks im Fenster waren nicht betroffen.

**Nicht behoben, schon auf der Basis vorhanden:**

- Ein Konstruktionspunkt an einer Körperecke springt still auf eine andere Ecke, wenn die Ecke wegfällt. Das betrifft die Ecke, nicht Fläche oder Rand. Der Test prüft die Ecke deshalb nur auf gleiche Lage und Referenz, nicht auf die Meldung nach dem Löschen. Vermutlich gehört es zu #40473. Text: `pr-text/issue-construction-point-corner.md`.
- Ein Konstruktionspunkt, der im Gesamtentwurf an einem platzierten Teil gesetzt wird, speichert nur den Ort und keinen Namen. Er geht schon verloren, wenn die Bohrung größer wird, und wird dann gemeldet.

## 2. Messung

Median, warm (7 Läufe). Kalt (3 Läufe) und die übrigen Werte stehen im PR-Text.

| Modell | Öffnen | bis zur Darstellung (ms) | Speicher (MB) | erste genaue Auswahl (ms) | Speicher danach (MB) |
|---|---|---|---|---|---|
| Einzelkörper, 576 Freiformbohrungen mit Verrundung | Basis, voll | 4.054 | 281 | 1.097 | 403 |
| | jetzt, voll | 4.187 | 284 | 1.076 | 403 |
| | jetzt, Ansehen | 4.725 | 335 | 1.504 | 455 |
| ein Teil, 600 verschiedene Körper, 1.800 Schritte | Basis, voll | 13.887 | 2.399 | 134 | 2.427 |
| | jetzt, voll | 12.758 | 1.771 | 144 | 1.811 |
| | jetzt, Ansehen | 13.474 | 1.797 | 229 | 1.807 |
| STEP-Baugruppe, 512 Teile, sechs Ebenen | Basis, voll | 1.938 | 201 | 143 | 334 |
| | jetzt, voll | 2.077 | 204 | 145 | 335 |
| | jetzt, Ansehen | 2.099 | 211 | 322 | 250 |

- Die Streuung innerhalb einer Zeile beträgt bis zu 12 Prozent. Kleinere Zeitunterschiede sagen nichts aus.
- Einziger Vorteil des Ansehens: In der Baugruppe sind nach der ersten Auswahl 250 statt 335 MB belegt. Die Auswahl dauert dafür 322 statt 145 ms.
- Beim Teil mit 600 Körpern enthält die Datei nur einen Teil der Zwischenstände. Deshalb werden in beiden Fällen 867 Schritte neu gerechnet, und auch beim Ansehen sind 399 von 600 Körpern im Speicher.
- Die STEP-Datei selbst öffnet immer voll: 9.255 ms kalt, 1.996 ms mit behaltenem Import.
- Bildzeiten sind nicht gemessen (keine Grafikkarte), die erste Bearbeitung ebenfalls nicht. Beides steht im PR-Text.

## 3. Geprüft

- `solidcraft-kernel-solidcore`, alle Unit-Tests: 3.213 bestanden, 21 ausgelassen, **3 fehlgeschlagen**. Dieselben drei scheitern auf der Basis `a5a2ebbfa8`. Text: `pr-text/issue-kernel-corner-tests.md`.
- `solidcraft-engine`, `part_geometry` und `view_pick`: 23 bestanden.
- `solidcraft-ui-egui`, `view_pick`: 40 bestanden.
- Clippy `--all-targets -D warnings` für `kernel-api`, `kernel`, `kernel-solidcore`, `engine` und `ui-egui`: sauber. `doc`, `io` und CLI waren es bei `123947dc26` und sind seither unverändert. Formatierung sauber.
- `xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`: bestanden.
- Nicht gelaufen: die ganze lokale CI, `wasm` und die übrigen `xtask`-Prüfungen auf dem neuen Stand (zuletzt bei `123947dc26`), Windows, macOS, die Web-App.

## 4. PR-Text

`pr-text/36919.md` ist angepasst: „Test change:“ ergänzt, „Part of #36919“ unverändert, automatische Namen nur noch als Verweis auf #45338, Sitzungsadresse gestrichen, Messung und Prüfungen neu.
