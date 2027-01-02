# Bericht zu 46163 und 46170

Grundlage: `750fa5b4cef9de0045a53551fa8eba758a5943dc`. Commit mit der Lösung: `22c383dfa85ee5cfa014661fc0896905530c5201`.

## Regel in Worten (auch für scx)

Die Flächen eines Objekts werden zusammengefügt, wenn mindestens zwei Gruppen von ihnen freie Kanten haben, die Datei also nicht selbst sagt, was zusammengehört. Ein Objekt ist in STEP ein `SHELL_BASED_SURFACE_MODEL`, in FreeCAD ein Objekt des Dokuments. Es zählt die Genauigkeit, die die Datei nennt: Jede Fläche darf um diesen Wert t daneben liegen, zwei Flächen also um 2·t auseinander. In STEP ist t die Angabe in `UNCERTAINTY_MEASURE_WITH_UNIT`, in FreeCAD die größte Toleranz der zusammengefassten Formen, höchstens 1 mm. Schließen die Flächen, ist das Ergebnis ein Volumenkörper, sonst ein offener Flächenkörper.

Nicht zusammengefügt wird in diesen Fällen:

- zwischen zwei Objekten, auch wenn sie sich berühren oder in einer Baugruppe liegen
- wenn sich an einer Stelle mehr als zwei Flächen treffen und deshalb offen ist, welche zusammengehören (mit Meldung)
- wenn die Flächen nur knapp weiter auseinander liegen als genannt (bis zum Zehnfachen, mit Meldung)
- bei Dateien, die SolidCraft selbst geschrieben hat
- bei Importen aus Designs, die vor dieser Änderung gespeichert wurden

Die Tests auf Ebene von Import und Engine prüfen nur Zahl der Körper, offen oder geschlossen, Volumen und Meldung. Interne Namen von solidcore stehen nur in Tests von solidcore. Die STEP-Testdateien liegen in `tests/step-regressions/faces_apart_*.step` und sind von Hand aus Formeln geschrieben, mit fremdem Namen im `FILE_NAME`. scx kann sie unverändert nutzen. Am scx-Code wurde nichts geändert.

## Stand der Bedingungen

| Bedingung | Ergebnis |
|---|---|
| 46163 a, v_05 als Körper | erfüllt, 47 547,61 mm³ |
| 46163 b | entfallen, nichts geändert |
| 46163 c, Fläche aus SolidCraft bleibt Fläche | erfüllt, mit Test |
| 46163 d, berührende Teile, offenes Blech | erfüllt, mit Tests. Einschränkung unten |
| 46163 e, ältere Designs | erfüllt, Test mit einem vor der Änderung gespeicherten Design |
| 46170, die drei Teile | je ein Körper: 149 352,25, 147 426,98 und 90 174,46 mm³ |
| 46170, Abstand bis 0,004 mm | erfüllt, wenn die Datei die Toleranz nennt |
| 46170, nicht schließend, zwei Objekte, ältere Designs | erfüllt, mit Tests |

## Grenzen

- Ein Kasten ohne Deckel, Fläche für Fläche geschrieben, bekommt die Meldung auch dann, wenn er offen gemeint ist. In der Datei ist das nicht von einer verlorenen Fläche zu unterscheiden. Flache Bleche und offene Rinnen bekommen keine Meldung.
- v_07 mit 0,001 mm und mehr wird ein Körper, trägt aber den Hinweis „needs repair“ wegen der Kante am Kugelpol. Dasselbe passiert heute schon bei v_08 mit geteilten Kanten.
- gross v_07 mit 0,004 und 0,01 mm bleibt offen. Ursache ist ein Fehler bei den Trimmkurven, der zu 46165 gehört.
- Objektnamen aus FreeCAD-Dateien gehen verloren („faces_apart (2)“). Das ist bei normalen Volumenkörpern schon vorher so.

## Laufzeit

Mit leerem Zwischenspeicher, je drei Läufe, Entwicklungs-Build: Gehäuse 0,8 auf 3,2 s, Gehäuse ohne Kuppel 0,6 auf 2,7 s, Deckel 0,2 auf 0,6 s, 1950 lose Flächen 5,4 auf 8,2 s (je ein Lauf). Das ist spürbar mehr, aber nur bei Dateien mit losen Flächen. Der Grund ist das Nähen und das Prüfen des fertigen Körpers. Dasselbe Gehäuse als Volumenkörper braucht vorher und nachher 1,5 s. Dateien mit geteilten Kanten werden nicht langsamer.

## Überschneidung mit fremden PRs

44616 und 44186 (beide Entwürfe von dudedagger42) ändern nach Angabe der Projektzentrale dieselben Dateien. Ich habe ihren Inhalt nicht gelesen und nichts übernommen. Konflikte sind in diesen Dateien zu erwarten: `solidcore-step/src/topology.rs`, `solidcore-step/src/units.rs`, `kernel-solidcore/src/step_in/mod.rs`, `parallel.rs` und `records.rs`. Nicht angefasst sind `assembly/seams.rs`, die Trimmkurven und `solidcore-cadir`.

## Tests

Auf dem Endstand, sofern nichts anderes dasteht:

| Lauf | Ergebnis |
|---|---|
| solidcore-step, alle | 627 bestanden, 3 ignoriert |
| solidcore-cadir, alle | 72 bestanden |
| cadmpeg, alle | 107 bestanden |
| kernel-solidcore, Import, Stitch, Repair | 521 bestanden, 7 ignoriert |
| kernel-solidcore, alle (vor den letzten zwei kleinen Änderungen) | 3470 bestanden, 21 ignoriert, 3 fehlgeschlagen; dieselben 3 scheitern ohne die Änderung |
| io, STEP und FCStd | 230 bestanden, 2 ignoriert |
| doc, Format und Import | 352 bestanden, 1 ignoriert |
| engine, STEP-Optionen und FCStd-Import | 66 bestanden |
| engine, Datei, Export, gespeicherte Designs, Platzierung, Verlauf (vor den letzten zwei kleinen Änderungen) | 1202 bestanden, 8 ignoriert |
| ui-egui, Timeline und Import | 323 bestanden, 1 ignoriert |

Nicht gelaufen sind die vollen Testreihen von engine und ui-egui und Clippy über alle Engine-Tests: Der Speicher (15 GB) reicht dafür nicht. Clippy lief dort nur für die Bibliothek und die geänderten Testdateien. Alles andere aus der Vorgabe ist sauber.

Die zwei letzten Änderungen: Die Größe einer Öffnung kommt jetzt aus einer vorhandenen solidcore-Funktion (`app-geometry` hatte die eigene Rechnung beanstandet), und die Meldung nennt zusätzlich Patch. Patch ist nötig, weil Stitch und Repair Part eine ganz fehlende Seite nicht schließen. Mit Patch und danach Stitch wird der Testblock ein Körper mit 47 547,61 mm³.

## Nebenbei gefunden

- `issue-fcstd-free-curves-warning.md`: Warnung über freie Kurven, die es in der Datei nicht gibt
- `issue-step-surface-model-many-shells.md`: Flächenmodell mit mehr als 1024 Schalen wird abgelehnt
