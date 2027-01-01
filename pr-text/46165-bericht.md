# Bericht zu 46165 und 46169

Code: Commit 2d5cf4838665e0f9ae1a69bd4289dc0feabd7860 auf Claim 7d01dd35b44928a8b48aea8855a872d08927d1f6 (main f449fcde2c4ec4530a1701a06ad0ee1f0ab98b9c). Der Commit ist über den Sitzungszweig `claude/determined-cerf-oue589` erreichbar, auf den PR-Zweig wurde nichts gepusht.

## Ursache (auf dem Claim nachgestellt)

Drei Schritte des Lesers fragen jeder für sich, ob ein Punkt am Pol liegt, und jeder mit einer anderen Reichweite:

1. Die Suche nach Nähten (`through_pole`, `winding` in `seams.rs`): angegebene Genauigkeit der Datei.
2. Die Seitenwahl der Kurven auf der Fläche (pcurves): höchstens 0,001 mm.
3. Die Prüfung des fertigen Datensatzes: noch feiner.

Liegt der Punkt zwischen zwei dieser Reichweiten, hält ihn der erste Schritt für den Pol und ergänzt keine Naht. Der zweite hält ihn nicht dafür und legt beide Benutzungen der vorhandenen Naht auf dieselbe Seite. Die Fläche geht verloren, der Körper bleibt offen. Das erklärt auch die Tabelle im Kommentar des Issues: Ist die Angabe feiner als der Versatz, sind sich alle Schritte einig.

Die kleinen Versätze (0,0001 mm in X, 0,002 mm in Y) haben dieselbe Ursache. Dort ging die Fläche nicht verloren, aber die Kernprüfung fiel durch.

## Die Regel in Worten (für scx)

- **Wann gilt ein Punkt als Pol?** Ein Eckpunkt, der eine Fläche mit Pol begrenzt (Kugelpol, Kegelspitze, Achspunkt einer Rotationsfläche), ist der Pol, wenn sein Abstand zum Pol höchstens so groß ist wie seine Genauigkeit. Gemessen wird der räumliche Abstand, in jeder Richtung gleich.
- **Welche Genauigkeit zählt?** Die größere von zweien: die Genauigkeit, die die Datei für das Teil angibt, oder das 1,5-fache der Toleranz, die sie für genau diesen Eckpunkt angibt. STEP kennt nur die erste. FreeCAD-Dateien haben die zweite.
- **Warum 1,5?** Die Toleranz einer Ecke hält sie quer zu ihren Kanten. Längs der Kante endet die Kante einfach am nächsten Punkt. Liegt der Pol längs so weit weg wie quer erlaubt, ist der Abstand Wurzel 2 mal Toleranz. In den Beispieldateien kam bis zum 1,24-fachen vor.
- **Wo liegt die Grenze?** Genau bei dieser Genauigkeit, bei der eigenen Toleranz zusätzlich bei höchstens 1 mm. Weiter entfernte Punkte bleiben, wo sie sind.
- **Was geschieht dann?** Der Punkt wird einmal, vor allen anderen Schritten, auf den Pol gesetzt. Seine Kanten laufen bis zum nächsten Punkt ihrer Kurve. Liegen beide Enden einer Kante am selben Pol, bleibt alles, wie es ist, damit keine Kante ohne Länge entsteht.
- **Dazu gehört:** Das andere Ende einer Naht, die zum Pol läuft, wird auf die Naht gesetzt, wenn es innerhalb derselben Genauigkeit liegt. In einem Teil, das mit der angegebenen Genauigkeit gelesen wird, bekommt ein Punkt mit einem Abstand bis zu dieser Genauigkeit eine Toleranz, die die Prüfung annimmt.

Der Import-Test in `crates/io/src/native_cad/tests.rs` prüft nur Flächenzahl, geschlossen, Volumen von Hand und die Kernprüfung. `domed_plate.step` liegt als eigene Datei daneben, die Maße stehen über dem Test. Ein Punkt dazu für scx: Die Kernprüfung läuft über `solidcraft_kernel::failing_check`, also über die Kernschicht. "needs repair" entsteht erst in `crates/doc` aus genau diesem Ergebnis.

## FreeCAD-Dateien

- Der voreingestellte Weg geht nicht direkt durch `solidcore-cadir`, sondern schreibt die Datei zuerst in STEP-Text um (`crates/cadmpeg/src/staged.rs`). Dabei gehen die Toleranzen der Ecken verloren. Nur "Import with cadmpeg" liest direkt.
- Beide Wege nutzen jetzt dieselbe Regel. Im STEP-Text-Weg werden die Punkte vor dem Umschreiben auf den Pol gesetzt.
- `region_tolerance` ist unverändert.

## Ergebnisse

- Platte STEP: alle 6 Versätze 7 Flächen, geschlossen, 28.515,516 mm³, keine Meldung.
- Gehäuse STEP: alle 12 geschlossen. Bei 0,0005 bis 0,002 mm ohne "needs repair", 127.905,5 bis 127.913,7 mm³.
- Platte FreeCAD: alle 19 gültigen geschlossen mit 7 Flächen. Auch die ungültige d0.004_0 kommt geschlossen an, wie vorher.
- Gehäuse FreeCAD: alle 4 gültigen geschlossen, 82 Flächen, 127.912,3 bis 127.915,6 mm³.
- Gehäuse mit Bohrung: alle 3 geschlossen, 83 Flächen.

## Zweite Ursachen am Gehäuse

Behoben, weil klein:
- Das Rand-Ende der Naht lag neben der Naht (SmFace Test #36).
- Ecken, die innerhalb der angegebenen Genauigkeit neben ihrer Kante oder Fläche liegen, bekamen eine zu kleine Toleranz (SmBrep Test #0 bis #3).

Offen:
- Gehäuse STEP mit 0,004 mm je Achse: geschlossen, aber weiter "needs repair". Der Versatz in drei Achsen ergibt Abstände von 0,005 bis 0,0077 mm, also mehr als die angegebenen 0,005 mm. "Comes in closed" aus dem Issue ist erfüllt.
- Liegt die Nahtkurve selbst 0,002 mm neben dem Pol, bleibt es beim bisherigen Verhalten. Das geht über beide Issues hinaus.

## Punkt außerhalb der Genauigkeit

Mit 0,006 und 0,02 mm je Achse kommen dieselben Meldungen wie vorher, in X "1 seam edges added" oder "1 edges split", in Y "needs repair". Eine Ausnahme gab es schon vor der Änderung: Bei 0,02 mm in Z, also längs der Achse, kommt keine Meldung. Das Teil ist dann ein richtiger Körper mit richtigem Volumen. `docs/step-import.md` beschreibt, dass Punkte bis 1 mm neben dem Kurvenende so gelesen werden. Wer Punkt 4 von "Done when" streng liest, sollte das wissen.

## Überschneidungen

- `seams.rs` (40003, 40638, 39014): nur drei Stellen sichtbar gemacht (`Axis`, `poles`, `axis`), sonst nichts geändert. Die Inhalte dieser PRs habe ich nicht gelesen. Wird dort `Axis` oder `axis` umgebaut, muss `assembly/poles.rs` nachziehen.
- `crates/kernel-solidcore/src/step_in/` (46163): nicht angefasst.

## Gespeicherte Designs

Neue Datei `crates/kernel/src/result_versions/pending/exchange-vertex-beside-a-pole.txt`.

## Was lief

| Was | Stand | Ergebnis |
|---|---|---|
| Alle Tests `solidcore-step` | dd235ac0 | 606 + 1 + 4 + 18 bestanden |
| Alle Tests `solidcore-cadir` | dd235ac0 | 74 bestanden |
| Alle Tests `solidcraft-io` | dd235ac0 | 1.854 bestanden |
| Alle Tests `solidcraft-cadmpeg` | dd235ac0 | 107 bestanden |
| Alle Tests `solidcraft-kernel-solidcore` | 32654286 | 3.466 bestanden, 3 fehlgeschlagen, übrige Testdateien bestanden |
| Engine, Filter step, import, freecad, fcstd, exchange | 2d5cf483 | 1.038 bestanden |
| Clippy, alle Ziele, Warnungen als Fehler: `cadmpeg`, `kernel-solidcore`, `io` | 44caab26 | sauber |
| Clippy ebenso: `solidcore-step`, `solidcore-cadir` | dd235ac0 | sauber |
| `xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `licences --check`, fmt | 2d5cf483 | sauber |
| `solidcraft-cadmpeg` ohne Standardfunktionen | 2d5cf483 | baut |
| CLI über alle Beispieldateien, Bilder | 44caab26 | siehe oben |

Nach 32654286 kamen nur die Reihenfolge einer `use`-Zeile, eine zusammengezogene Bedingung und ein Satz in der Dokumentation dazu.

Die drei Fehlschläge in `kernel-solidcore` betreffen Verrundungen und schlagen auf dem Claim ohne meine Änderung auch fehl: `a_round_ending_in_an_earlier_round_matches_both_together`, `the_box_corner_g2_patch_is_a_closed_solid_curvature_continuous_to_its_neighbours`, `a_long_setback_keeps_the_g2_patch_inside_the_box`. Ob sie auch in der CI rot sind oder nur in dieser Umgebung, habe ich nicht geprüft. Deshalb gibt es dazu keinen Issue-Text.

Gegenprobe: Ohne den neuen Schritt schlagen 4 der 5 neuen Tests in `solidcore-step` fehl. Der fünfte prüft die Grenze und besteht in beiden Fällen.

## Was nicht lief

- `cargo xtask ci` als Ganzes, der wasm-Bau und der Bau mit dem Kernel-Ersatz (`kernel-stub`).
- Die Engine-Tests außerhalb des oben genannten Filters.
- Die App-Oberfläche: Die Bilder stammen aus der CLI.
