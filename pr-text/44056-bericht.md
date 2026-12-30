# Bericht zu PR 44056 (Zweig `claude/counterbore-draft`)

Zwei Commits direkt auf `a5ba53da5dde561b6d6df703e8dc983a7b7ce889`, der zweite auf dem ersten. Kein Merge, kein Rebase, nicht auf den PR-Zweig gepusht. Beide liegen in der Geschichte von `claude/charming-meitner-h28kun`.

| Commit | Inhalt |
| --- | --- |
| `7c53277228acbb103ae3fee546c12cff61a209c2` | bherbrucks Pflichtpunkte a) und b). Lässt sich allein übernehmen |
| `c1ea00c1deba85a5b484e222c12dc5a966927148` | die Hinweise 5094328692, 5094328695 und 5094328710, die später kommen dürfen |

Derselbe Inhalt für 44292: `3e6b16319e85ca343f76b06dc7f34cb0409908a6` und `706f684e84b14273f0b92508fb24b307cc12ebab`.

Die Bot-Hinweise und den Kommentar 8211211577 konnte ich nicht im Original lesen, die Sitzung hat auf `tangency-labs/solidcraft` über die API keinen Zugriff (HTTP 403). Gearbeitet habe ich nach den Kurzfassungen im Auftrag und nach dem Code.

## bherbrucks Punkte

- **a) Senkungsdurchmesser in Zoll (auch 5094328701):** behoben. `wall_rows` und `rim_diameter` lesen den Durchmesser wie die Tiefe mit `length_as_cut`. Ein Test im Zoll-Entwurf prüft sein Beispiel: 0.5 mit Tiefe 0.25 und 2° ergibt 0,51746 in, das Fenster zeigt mit den voreingestellten Nachkommastellen 0.5175 in. Dieselbe falsche Lesart hatten das Schnittbild im Fenster und der Umriss beim Verschieben, auch dort behoben.
- **b) `hole_reads` (auch 5094328687, Major):** behoben. Die Funktion gibt `None` zurück für eine Senkung mit Winkel, die ab der Lage gemessen wird, und für einen fernen Sitz mit Winkel. Die Bohrung liest dann alle Körper. Dasselbe gilt für Bohrungen an Skizzenpunkten (`hole_axis_reads`), die ab der Lage gemessen werden.
- **Dazu gefunden, gleiche Funktion:** Ein ferner Sitz mit gerader Wand zählte in `hole_reads` gar nicht mit. War er viel breiter als die Bohrung, fehlte ein Nachbarkörper ebenso. Er zählt jetzt mit seinem Durchmesser.
- **c) Alte Entwürfe mit so einer Blechtasche:** weder beim Öffnen noch nach der nächsten Änderung von selbst. Beleg unten.

Satz für die Beschreibung:

> A design saved with 0.77.0 that has such a pocket opens with the pocket as it was saved: opening rebuilds the design, finds that the body came out differently, keeps the saved body as a step of its own and names it in a message, and Undo of that step shows the corrected pocket.

Beleg:

- Ein Entwurf eines anderen Builds wird beim Öffnen ab dem ersten Schritt neu gerechnet, dessen Ergebnisnummer sich geändert hat (`crates/doc/src/model_cache.rs:1312`, `up_to_first_changed`). Seit v0.77.0 sind alle sieben Nummern gestiegen, auch die der Skizzen (57 auf 61). So ein Entwurf wird also neu gerechnet.
- Weicht ein Körper dabei ab, bleibt der gespeicherte stehen: „the rebuild is compared with the model the file kept, body by body. A body that came out differently is kept as it was saved" (`crates/engine/src/cmd/open_saved_model.rs:1` bis `9`). Das prüft der Test `a_rebuild_that_differs_from_the_saved_model_keeps_the_saved_model` (`crates/engine/src/cmd/file.rs:13192`).
- Die Tasche weicht deutlich ab (im Beispiel der PR 162,5 statt 129,1 mm³), der Vergleich findet sie also.
- `solidcraft-cli --in` nimmt den neu gerechneten Körper.
- Einen mit 0.77.0 gespeicherten Entwurf habe ich dafür nicht geöffnet, eine solche Datei liegt hier nicht vor. Die Aussage stützt sich auf den Code und den genannten Test.
- Entwürfe aus Entwicklungsständen mit denselben Nummern wie der neue Build behalten die alte Form, bis der Schritt oder einer davor neu gerechnet wird.

## Die Punkte, die später kommen dürfen

- **5094328692, gemeldeter Durchmesser an der Mündung:** im zweiten Commit behoben. `hole_drilled_in` bekommt das Modell vor der Bohrung und zählt die Tiefe ab der Eintrittsfläche. `hole_drilled_with` hat kein Modell und nennt für diesen einen Fall keine Mündung mehr statt einer falschen.
- **5094328695, Anzeige im Fenster:** im zweiten Commit behoben, auch für den Umriss beim Verschieben. Wird die Bohrung im Fenster neu auf eine Fläche gesetzt, zählt die Tiefe ab dort, wie OK es macht. Bei anderen Skizzenpunkten als beim Öffnen steht keine Mündung da, weil sie erst nach dem Rechnen feststeht.
- **5094328710, Zuschlag für den Schraubenkopf auf der Gegenseite:** im zweiten Commit behoben. Edit Feature merkt sich, ob der Kopf den Sitz bestimmt hat. Der Zuschlag gilt nur, solange Schraube, Kopf und Durchmesser unverändert sind, wie beim nahen Sitz.
- **5094328684, `hole_callout.rs:1656`:** nicht geändert, siehe unten.

Die Tiefe ab der Eintrittsfläche liefert für die beiden ersten eine Funktion, `hole_entry_shift` in `crates/doc/src/eval.rs`.

## Warum 5094328684 bleibt

- Die beiden Sitze einer Bohrung werden dort nicht vermengt. Die Flächen der Gegenseite heißen `far_cbore:` und `far_csink:` und werden schon in `hole_callout.rs:1611` bis `1619` übergangen.
- Es bleibt der Fall zweier Bohrungen, die von gegenüberliegenden Flächen kommen, etwa durch Spiegeln. `bore_copies::relate` (`crates/feature-holes/src/bore_copies.rs:147`) nimmt einen Kegel als Zylinder mit dem Halbmesser der Mündung. So war es für Kegelsenkungen schon vorher.
- Falsch wird das nur, wenn die Tiefen beider Sitze zusammen größer sind als die Platte dick ist und die Mündungen sich in der Draufsicht überdecken. Dann lehnt die Beschriftung das Zählen mit Grund ab. Eine falsche Anzahl schreibt sie nicht.
- Genau wird es erst mit zwei Halbmessern je Wand. Das ändert den öffentlichen Typ `Bore`, die Vorauswahl der Paare und das Verhalten aller Kegelsenkungen. Das ist keine kleine Änderung und gehört in einen eigenen PR.

## Geprüft (auf `c1ea00c1de`)

- `cargo fmt` und Clippy mit `-D warnings` und `--all-targets`: sauber, für den ersten Commit mit `solidcraft-doc` und `solidcraft-ui-egui`, für den zweiten dazu mit `solidcraft-engine`.
- `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `ui-text-ids`, `raw-files`: ohne Befund.
- Tests nach Namensteil:

| Crate | Tests | Ergebnis |
| --- | --- | --- |
| `solidcraft-doc` | `hole` | 228 bestanden, 4 ausgelassen |
| `solidcraft-engine`, integration | `hole` | 522 bestanden, 1 gescheitert |
| `solidcraft-engine`, lib | `hole` | 1023 bestanden, 3 ausgelassen |
| `solidcraft-engine`, lib | `cmd::sheet` | 953 bestanden, 1 ausgelassen |
| `solidcraft-engine`, lib | `schema::hole` | 5 bestanden |
| `solidcraft-ui-egui` | `hole` | 397 bestanden, 2 ausgelassen |
| `solidcraft-ui-egui` | `counterbore`, `footprint` | 12 und 11 bestanden |

- Der gescheiterte ist `sheet_3d_first::check_2_a_closed_tube_is_whole_with_a_warning_and_unfolds_once_slit`. Er steht mit demselben Wert (36.249,14 mm³) in `tests/KNOWN_FAILING_TESTS` und hat mit der Änderung nichts zu tun.
- Drei der 1023 (`corner_trim_whole_slope_…`) brachen im ersten Lauf ab, weil neben einem Build unter 256 MB Speicher frei waren. Einzeln wiederholt bestehen sie.
- Jeder neue Test scheitert ohne die Korrektur, und zwar an dem Fehler, den er abdeckt. Nachgewiesen habe ich das am Stand von 44292, der dieselben Korrekturen und Tests enthält, nicht noch einmal hier: `a_hole_reads_every_body_its_mouth_reaches`, `a_leaning_counterbore_measured_from_its_position_opens_at_the_face_it_enters`, `an_edited_counterbores_mouths_show_as_they_are_cut`, `the_dragged_footprint_reads_a_bare_number_in_the_designs_unit` und der Zoll-Fall in `counterbore_wall_angle_shows_what_the_mouth_opens_to_and_reopens`.

## Nicht gelaufen

- Der erste Commit allein: nur Format und Clippy, keine Tests.
- Die vollständigen Testläufe, der wasm-Bau und `cargo xtask ci`.
- Neue Bilder. Das Fenster sieht gleich aus, nur Zahlen darin ändern sich.

## Geänderte vorhandene Testzeilen

- In `counterbore_wall_angle_shows_what_the_mouth_opens_to_and_reopens` (`crates/ui-egui/src/dialogs.rs`) nutzt die Hilfsfunktion `mouths` jetzt eine gemeinsame `texts`. Die Erwartungen sind dieselben, dazu kommt der Zoll-Fall.
