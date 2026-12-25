# Offene Punkte zu #40625 und #40626

Alles hier ist gemeldet, nichts davon ist in #40626 geändert.

## Bestehende Fehler in der Nähe

1. **Scale mit Körpern aus mehreren Teilen um den Ursprung, die Mitte oder einen Punkt mit festen Zahlen.** Alle Körper bekommen dieselben Zahlen in ihren eigenen Koordinaten. Gemessen auf `main` (Nightly `26dd4cd048`): Der Pfosten bei x = 160 bis 170 mit Faktor 2 um den Ursprung landet bei 220 bis 240 statt bei 320 bis 340. Mit einem Punkt an einem Teil ist das seit #40476 (`2ff06a2a79`) richtig. Für die anderen drei Fälle braucht es eine eigene Markierung im Format, weil `origin` und `centre` keine haben.
2. **Eine Ecke an der zweiten Platzierung eines Teils** (`Post part:2`) wird an der ersten Platzierung gelesen. Die Referenz speichert nicht, welche Platzierung gemeint war. Move um eine Kante macht es dort richtig.
3. **Replace Face folgt dem Zielteil nicht.** Gespeichert wird eine feste Ebene, nicht die Fläche. Wird das Zielteil danach bewegt, bleibt das Ergebnis stehen. Das war vorher so und bleibt so. Folgen würde es nur mit einer gespeicherten Referenz, also einem neuen Feld im Format.

4. **Gewinde je Körper.** Scale rechnet die gespeicherten Gewinde jetzt mit dem Maßstab des eigenen Körpers um (#40476). Einen eigenen Test dafür gibt es nicht: Ein Gewinde bleibt nur bei einem Faktor erhalten, der praktisch 1 ist, und dann ist kein Unterschied messbar.

## Weitere Werkzeuge mit demselben Weg?

Verglichen wurde je Werkzeug dieselbe sichtbare Lage: das zweite Teil an Ort und Stelle gebaut, und an anderer Stelle gebaut und dorthin verschoben. Die Ergebnisse müssen gleich sein. Gemessen auf dem Nightly `0.72.0-nightly.20261225.242.1` per Befehl, mit der Wurzel, dem einen und dem anderen Teil aktiv.

- **Falsch:** Scale und Replace Face. Beide sind in #40626 behoben.
- **Richtig:** Extrude (To und From Object), Revolve (To Object), Hole (To Object), Thread (Up To), Loft zwischen zwei Flächen, Align (Fläche, Flächenmitte, Ecke), Move um eine Kante, Mirror an einer Fläche, Rectangular Pattern (To Object), Circular Pattern um eine Kante, Split Body und Split Face mit einer Fläche als Werkzeug.
- **Nicht betroffen:** Hole nimmt als Bezugskante keine Kante eines anderen Körpers. Draft nimmt als neutrale Ebene nur eine Ebene.
- **Nicht geprüft:** Shaft Spline mit Welle und Anfangsfläche an verschiedenen Teilen, Surface Trim, Surface Fillet und Surface Chamfer zwischen zwei Teilen.

## Zusammenführen

- **#39431** ändert in `replace_face` dieselbe Zeile (`crates/engine/src/cmd/features_more.rs`, Normale der Zielfläche). Beides muss bleiben: `target_face_normal` von dort und das Umrechnen der Ebene von hier.
- **#40468** ändert in `crates/doc/src/eval.rs` dieselbe Stelle von Scale. Beides muss bleiben: die Prüfung `placed_by_what_is_there` von dort und der Rahmen des ersten Körpers von hier. Der Konflikt besteht schon mit #40476.

## Berichtigung im Issue #40625

Der Satz unter der Tabelle nennt eine um 30 mm verschobene Platte. Dort liegt der angeklickte Punkt (60, 0, 0) auf der Kante der Platte selbst, und x = 70 ist deren eigene Ecke. Als Beispiel taugt das nicht. Mit 10 mm ist die Platte frei, und der benutzte Punkt ist ebenfalls x = 70 (nachgemessen auf demselben Nightly). Richtig muss es heißen: "with the plate moved by 10 mm and the post left at (60, 0, 0), the point used is x = 70". In `issue-scale-other-part.md` ist es geändert.

## Berichtigung in den Formatvermerken

Beide Vermerke zu Scale sagten, 0.72.0 baue ein solches Design wie früher. Nachgemessen: 0.72.0 rechnet wie früher, bemerkt die Abweichung, warnt und behält den gespeicherten Körper. Der Satz ist in #40626 (`9849451363`) in beiden Dateien berichtigt, auch in `scale-about-placed-point.rs` aus #40476. Für #40476 allein habe ich deshalb keinen neuen Kopf gemacht.
