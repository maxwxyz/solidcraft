# Bericht zu PR 44147, zweiter Durchgang (Hole Access)

Commit: `1b917f3e5ec34ab2151d1900e9f59283ef497cc2`, ein Commit direkt auf `c3fe76cbc5df0b03ef5b63173192988b20b2a2aa`, kein Merge von `main`. Nur auf dem Sitzungszweig `claude/brave-lamport-8gwxv5`. Auf GitHub wurde nichts geschrieben.

Die Kommentare selbst konnte ich nicht lesen: Der Zugriff auf `tangency-labs/solidcraft` über die Schnittstelle ist hier gesperrt (403). Grundlage sind Deine beiden Zusammenfassungen und der Code.

## Pflicht aus der Durchsicht von bherbruck

1. **Sackloch ohne Spitzenwinkel.** Der Hinweis trifft zu: Eine flache Schneide bis zur Kegelspitze schnitt in das eigene Teil. Ohne Winkel hat die Schneide jetzt die Spitze, die der Grund der Bohrung hat, bei kleinerem Durchmesser entsprechend kürzer. Flacher Grund und Durchgangsbohrung: flach. Im Feld steht jetzt derselbe graue Hinweis wie beim Schneidendurchmesser, "As the hole"; ein längerer Text passte nicht in das Feld. Test: `a_cutter_without_a_point_angle_has_the_point_of_the_blind_hole` (6 mm, 12 mm tief, 118 Grad).
2. **5094523307, `basis_of`.** Trifft zu. Die Reihenfolge des Einbaus und der Schritt jedes Körpers gehen in die Kennung ein. Test: `another_order_of_installation_ends_an_earlier_answer`.
3. **5094523280, `Scene::named`.** Trifft zu. Geprüft wird, ob das Vorkommen einen Körper hat. Test: `a_part_named_twice_is_the_same_part`.
4. **5094523300, `free_space`.** Trifft zu. Der betrachtete Bereich deckt Messradius und Säule der Bohrung ab. Test: `a_small_max_radius_does_not_hide_what_stands_in_the_holes_column`.
5. **5094523320 und 5094523313, Lage der Teile.** Trifft beides zu. Die Prüfung im Fenster rechnet mit den Teilen, wie sie zu sehen sind (Explosionsansicht, laufender Zug, Bewegungsvorschau), und merkt sich diese Lage. Stehen die Teile danach woanders, verfallen Text und rote Körper, auch wenn die Antwort erst dann eintrifft. Dieselbe Lage bekommt die Prüfung, wenn sie über die Steuerung auf einer Kopie läuft. Tests: `hole_access_reads_and_draws_the_parts_where_they_show`, `a_hole_access_copy_read_has_the_parts_where_they_show`.

## Im selben Commit

- **5094523333, Spitze im Fenster.** Trifft zu. Das Fenster zeichnet die Spitze. Test: `hole_access_draws_the_tools_point`.
- **5094523327, Vorschau baut das Werkzeug selbst.** Trifft zu. Die Antwort enthält das geprüfte Werkzeug (`tool`), Prüfung und Vorschau bauen es mit derselben Funktion `tool_part_body`. Test: `the_reply_lists_the_tool_as_it_was_checked`.
- **5094523304, `found.through`.** Trifft zu. Es zählen nur die Körper, die gebohrt werden sollen. Test: `a_hole_through_the_bodies_to_drill_can_be_drilled_from_below`.
- **5094523266, Nachweis.** Zeile in `attribution/pending/hole-access.md`.
- **5094523274, Rechnungen nach solidcore (`hole_access.rs:100`).** Kein größerer Umbau: `cargo xtask app-geometry` zählt in der Datei nichts neu, weder vor noch nach der Änderung. Die eine neue Rechnung, die Spitze bei kleinerem Durchmesser, liegt in `cad-geom` (`straight_tool::narrower_point`) mit eigenem Test.

## Nur im Text des Befehls

- **5094523285:** Eine Überschneidung bis 0,01 mm³ gilt als Berührung und wird nicht gemeldet.
- **5094523290:** Schaft oder Halter, die nur seitlich anliegen, gelten als frei.

## Was gelaufen ist

- `solidcraft-engine`, Testziel `integration`, Filter `hole_access`: 26 bestanden, 0 fehlgeschlagen. Sechs davon sind neu.
- `solidcraft-ui-egui`: Filter `hole_access` 4 bestanden (drei neu), Filter `dialogs_assembly` 306 bestanden, 4 abgeschaltet (einer davon mein eigener Lauf für die Bilder, der nicht im Commit ist), Filter `copy_read` 8 bestanden. Nach diesen Läufen habe ich im Fenstertest nur noch `hypot` durch die erlaubte Funktion `det_hypot` ersetzt und `hole_access` erneut laufen lassen: 4 bestanden.
- `cad-geom`, Filter `straight_tool`: 5 bestanden, einer neu.
- Gegenprobe: Jede Korrektur einzeln abgeschaltet, der zugehörige neue Test scheitert jeweils. Ausnahmen: `the_reply_lists_the_tool_as_it_was_checked` prüft ein neues Feld der Antwort, `a_narrower_tool_with_the_same_point_angle_has_a_shorter_point` eine neue Funktion; ohne sie ließen sich beide nicht erfüllen, eine eigene Gegenprobe gab es dafür nicht.
- Format und Clippy mit `-D warnings --all-targets` für `solidcraft-engine`, `solidcraft-ui-egui` und `cad-geom`: sauber.
- `cargo xtask` app-geometry, mesh-decisions, layers, lists, ui-containers: ohne Befund. `i18n --check --no-registry`: ohne Befund.

## Was nicht gelaufen ist

- `cargo xtask i18n` mit Abgleich der Befehlsnamen: Er baut dafür das ganze Kommandozeilenprogramm und wurde hier nach acht Minuten abgebrochen. Neue Befehlsnamen gibt es in dieser Änderung nicht.
- `cargo xtask ci` als Ganzes, der Bau für den Browser, die übrigen Tests und eine echte Grafikkarte.

## Gut zu wissen

- In einer Explosionsansicht gilt die Antwort für die auseinandergezogene Lage. So rechnet auch der Befehl. Nach dem Wechsel der Ansicht kann es nötig sein, die Bohrung neu zu wählen.
- Neue Bilder: `pr-text/44147-point.png` (ohne Winkel, Spitze wie die Bohrung, mit dem Hinweis im Feld) und `pr-text/44147-point-given.png` (90 Grad eingegeben), beide im Schnitt. Gezeichnet auf dem Prozessor, nicht auf einer Grafikkarte.
