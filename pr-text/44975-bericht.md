# Bericht zu PR 44975 (#44973, gespeicherte Messungen am Modell): Beschriftung unter dem Menüband und 16 Hinweise

Kopf: `0400598ea68e39baf54555017fb5a42762146da7`, sieben Commits direkt auf `31ccd14fb385bb96d6a2d05ea77b2949e2724bac`, kein Merge von `main`. Nur auf dem Sitzungszweig `claude/brave-lamport-8gwxv5`. Der PR-Zweig ist unverändert, auf GitHub wurde nichts geschrieben.

## Stimmt der Fehler?

Ja, in allen drei Fällen, bei 1280 × 720 und bei 900 × 600. Das Menüband reicht jeweils bis y = 158.

| Fall | vorher (y der Beschriftung) | nachher |
|---|---|---|
| Wert ohne Zeichnung (Volumen), 1280 × 720 | 121 bis 143, ganz verdeckt | 219 bis 241, frei |
| Wert ohne Zeichnung, 900 × 600 | 107 bis 129, ganz verdeckt | 204 bis 226, frei |
| Wert mit Zeichnung, Bohrung unter dem Menüband, 1280 × 720 | 151 bis 173, zum Teil verdeckt | 164 bis 186, frei |
| Wert mit Zeichnung, 900 × 600 | 155 bis 177, zum Teil verdeckt | 164 bis 186, frei |
| Volumen auf y = 90 gezogen, 900 × 600 | nicht zu greifen, bleibt liegen | bleibt am unteren Rand des Menübands bei 164 |

Behoben in `c445f8c003a`:

- Neue Funktion `shell::label_space`: der Teil der Ansicht, den Menüband, Paneele, Ansichtswürfel und Navigationsleiste frei lassen. Sie nutzt `workspace_content` und `viewport_layout::free_rect`.
- Dieser Teil gilt für neue Beschriftungen, für gespeicherte Positionen und als Grenze beim Ziehen. Auch die Beschriftung im offenen Measure-Fenster hält sich daran.
- Eine gespeicherte Position ist ein Anteil dieser Fläche und damit in jeder Fenstergröße sichtbar. **Folge:** Positionen, die mit einem früheren Stand von 42213 oder 44975 gespeichert wurden, erscheinen etwas verschoben. `main` (`838ec51f49`) kennt noch keine solchen Positionen.
- Offene Werkzeugfenster zählen nicht zur Grenze beim Ziehen. Eine von Hand gesetzte Beschriftung kann unter einem später geöffneten Fenster liegen. Neue Beschriftungen weichen ihm aus.

Test: `kept_labels_can_be_read_and_grabbed_in_a_small_window` in `measurement_ui_tests.rs`, für beide Größen: neu, dreimal gezogen, fünf gespeicherte Positionen am Rand. Mit der alten Fläche rot.

Bilder in `pr-pictures/`: `kept-label-1280-before.png`, `kept-label-1280-after.png`, `kept-label-900-before.png`, `kept-label-900-after.png`, `kept-label-drag-before.png`, `kept-label-drag-after.png`. Das Vorher ist derselbe Bau mit der alten Fläche, nicht ein eigener Bau von `31ccd14fb3`. Auf dem Intel-Mac habe ich nicht getestet.

## Antwort je Hinweis

14 treffen zu und sind behoben, einer ist Absicht (11), einer ist eine Entscheidung der Maintainer (13). Zu jedem behobenen Fehler im Programm gibt es einen Test, der ohne die Änderung rot ist. Ausnahmen stehen dabei.

1. **5105392305, Auskoppeln eines Entwurfs mit wartender Messung.** Trifft zu, behoben (`148a4082138`). Eine Messung an einem unterdrückten Körper im verknüpften Entwurf ging verloren, wenn der Entwurf um die Verknüpfung ausgekoppelt wurde. Jetzt geht sie mit und wartet dort.
2. **5105392312, Verknüpfung auflösen.** Trifft zu, behoben (`148a4082138`). Die Messung wartet jetzt auf den Körper im übernommenen Verlauf. Lässt sich der Verlauf nicht übernehmen, bleibt es bei „lost“: Der Körper kann dann nicht mehr zurückkommen.
3. **5105392320, Verknüpfung mit Komponenten.** Trifft zu, behoben (`148a4082138`). Die Messung kam dort nie zurück.
4. **5105392327, Wand mit geteiltem Rand ohne Bogen.** Trifft zu, behoben (`759e71790b4`). Aufeinander folgende Stücke des Randes ergeben den Bogen jetzt zusammen.
5. **5105392332, Geometrie nach solidcore.** Trifft für die Wahl des Randes und das Zusammenfassen seiner Stücke zu, beides liegt jetzt in `cad-geom` (`759e71790b4`). In der Engine bleibt, welche Kanten gefragt werden. `cargo xtask app-geometry` besteht.
6. **5105392338, Rückweg unterdrückt.** Trifft zu, behoben (`6cdb877bd17`). Die Messung stand auf „lost“, obwohl ihr Körper in der Komponente lag.
7. **5105392340, Umwandlung in Blech.** Trifft zu, behoben (`6cdb877bd17`). Eine Messung konnte den Körper einer anderen Platzierung lesen und zeigte dessen Volumen.
8. **5105392343, Beschriftung verschieben erneuert das Modell.** Trifft zu, behoben (`7c570a76ca1`). Die platzierten Teile wurden bei jedem Verschieben neu erstellt. Jetzt bleiben sie, wie sie sind.
9. **5105392344, Beschriftung neben einem Fenster unter dem anderen.** Trifft zu, behoben (`c445f8c003a`). `viewport_layout::clear_place` sucht den nächsten Platz, der unter keinem Fenster liegt. Der Test nimmt die Rechtecke aus dem Hinweis und prüft die neue Funktion selbst, eine Gegenprobe gibt es dafür nicht.
10. **5105392350, Abstände kehren nach dem Ausblenden zurück.** Trifft zu, behoben (`0400598ea68`).
11. **5105392351, zweiter Klick auf die Abstandszeile blendet aus.** Richtig beobachtet, aber Absicht. #44972 verlangt „Another click hides it“ als eine Regel für das ganze Fenster. Nichts geändert, gehört unter „Rationale“ in 44974.
12. **5105392355, mehrere Fenster teilen sich die Flächen für den Mauszeiger.** Trifft zu, behoben (`c445f8c003a`). Jedes Fenster prüft gegen seine eigenen Beschriftungen. Der Test fragt mit der Kennung eines anderen Fensters, ein zweites Fenster öffnet er nicht.
13. **5105392358, „Changes a default“.** Keine Sache des Codes. Dass Keep jetzt auch anzeigt, steht offen unter „Rationale“, und #44973 verlangt es. Eine Einstellung für das alte Verhalten gibt es nicht, ein „yes“ in der Form der Vorlage müsste aber eine nennen. Das entscheiden die Maintainer. Bis dahin würde ich „no“ mit der Begründung stehen lassen.
14. **5105392362, doppelte Kennungen.** Trifft zu, behoben (`d419df44bce`). In der Ansicht steht jetzt wie in den Listen „Not measured“ statt des Wertes der anderen Messung.
15. **5105392368, gesetzte Beschriftungen und Ausweichspalte.** Trifft in beiden Teilen zu, behoben (`c445f8c003a`). Test: `new_kept_labels_make_way_for_placed_ones`, für beide Teile einzeln rot.
16. **5105392372, Dokumentation.** Trifft zu, der Satz in `docs/kept-measurements.md` ist berichtigt (`c445f8c003a`). Kein Test, reiner Text.

**Für die anderen PRs:** Die Fehler aus 1, 2, 3, 6, 7 und 8 stecken im Code von 42213, der Fehler aus 4 und 10 im Code von 44974. Die Commits `148a4082138`, `6cdb877bd17`, `7c570a76ca1`, `759e71790b4` und `0400598ea68` sind deshalb getrennt gehalten. Ob sie sich dort ohne Anpassung übernehmen lassen, habe ich nicht geprüft.

## Was gelaufen ist

Die Bibliothekstests und Clippy für Engine und Oberfläche liefen auf einem Stand, der sich von `0400598ea68` nur in einer Testzeile von `cad-geom` unterscheidet (eine überflüssige `sin(π/2)`, die Clippy dort nicht zulässt). Alle Läufe auf Linux, Profil `ci` ohne Optimierung.

- `solidcraft-engine`, Filter `measure`, `browser`, `schema`, `component_extract`, `component_link`, `markups`, `transfer`, `joints`, `undo`, `sheet_convert`: 2699 bestanden, 0 gescheitert, 14 übersprungen.
- `solidcraft-ui-egui`, Filter `measure`, `kept`, `context_menu`, `browser`, `canvas::tests`, `viewport_layout`, `shell`, `label`: 1560 bestanden, 1 gescheitert, 9 übersprungen. Gescheitert ist `a_batch_that_inserts_a_design_measures_its_clearance_checks_beside_the_window`, weil neben dem parallel laufenden Bau nur 183 MB Speicher frei waren und der Befehl 256 MB verlangt. Ohne parallelen Bau besteht er (Filter `insert_design`: 21 bestanden, 0 gescheitert).
- `solidcraft-doc`, alle Bibliothekstests: 3542 bestanden, 0 gescheitert, 41 übersprungen, auf `0400598ea68`.
- `cad-geom`, `reading_marks`: 14 bestanden, auf `0400598ea68`.
- Clippy (`--all-targets -- -D warnings`) für die vier Pakete, `rustfmt --check` für die geänderten Dateien: sauber. Die sechs Commits davor sind einzeln mit Clippy geprüft, jeweils in den Paketen Engine oder Oberfläche, die sie ändern: sauber. Ihre Tests liefen nur am Ende zusammen.
- `cargo xtask` `app-geometry`, `mesh-decisions`, `layers`, `lists`, `ui-containers`, `i18n --check --no-registry`, `assets` und `scripts/test-format-pending.sh`: bestanden.
- Neue Texte in der Oberfläche gibt es nicht, daher auch keine neuen Übersetzungen in ar, he, ja, vi und zh.
- `git merge-tree`: keine Konflikte mit `main` bei `bbf3c1b300` und `838ec51f49`, mit 44542 (`971e87e65c`) und 44804 (`abaa0a26cf`). Mit 44617 (`bdd3d3375e`) der bekannte Konflikt in `crates/engine/src/lib.rs`.

## Was nicht gelaufen ist

`cargo xtask ci` als Ganzes, der wasm-Bau, die übrigen Tests, ein Lauf auf einer echten Grafikkarte und auf dem Mac, ein echtes zweites Fenster.

## Geänderte Sätze der Beschreibung

Unter „Rationale“ den Punkt „Labels keep clear of each other“ ersetzen:

> - **Labels stay where they can be read and grabbed.** They keep to the part of the view that the ribbon, the panels, the navigator and the navigation bar leave free, clear of each other and of the open Measure window. No line runs over a label. A label dragged somewhere stays there, and it can't be dropped under the ribbon. Its place is saved as a share of the free part, so it shows in a smaller window too.

Den Punkt „Rationale“ ergänzen:

> - **A second click on a value in Measure hides it**, also on the distance row, which stayed before. #44972 asks for one rule for the whole panel.

Unter „Validation“ den Kopf auf `0400598ea68e39baf54555017fb5a42762146da7` setzen, die Zahlen ersetzen und ergänzen:

> - `solidcraft-engine` library tests of measuring, the Browser, links, transfers, joints and undo: **2699 passed, 0 failed, 14 ignored**.
> - `solidcraft-ui-egui` library tests of Measure, kept measurements, the canvas, the view layout, the Browser and the context menus: **1560 passed, 1 failed, 9 ignored**. The one that failed is `a_batch_that_inserts_a_design_measures_its_clearance_checks_beside_the_window`: a build running beside it left too little memory for its check. Run again without the build, it passed.
> - `solidcraft-doc` library tests: **3542 passed, 0 failed, 41 ignored**.
> - Labels in windows of 1280 × 720 and 900 × 600, new, dragged and from a saved place: always clear of the ribbon, the Browser and the navigator. The test fails with the old bounds.
> - Clippy also for `solidcraft-doc` and `cad-geom`: clean.

Unter „Screenshots“ ergänzen:

> A window of 900 × 600, a volume and a diameter kept. Before, the volume's label is under the ribbon:
>
> ![The volume's label hidden by the ribbon](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/brave-lamport-8gwxv5/pr-pictures/kept-label-900-before.png)
>
> After:
>
> ![Both labels clear of the ribbon](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/brave-lamport-8gwxv5/pr-pictures/kept-label-900-after.png)

Die Bilder `kept-eye-*.png` zeigen noch den Stand vor diesen Commits. Beschriftungen können dort an etwas anderer Stelle liegen.
