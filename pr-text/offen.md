# Offene Punkte zu #40625 und #40626

Alles hier ist gemeldet, nichts davon ist in #40626 geändert. Stand: `7ebbda3346`.

## Bestehende Fehler in der Nähe

1. Erledigt in #40874: Scale mit Körpern aus mehreren Teilen um den Ursprung, die Mitte oder einen Punkt mit festen Zahlen (Issue #40872).
2. **Eine Ecke an der zweiten Platzierung eines Teils** (`Post part:2`) wird an der ersten Platzierung gelesen. Die Referenz speichert nicht, welche Platzierung gemeint war. Move um eine Kante macht es dort richtig.
3. **Replace Face folgt dem Zielteil nicht.** Gespeichert wird eine feste Ebene, nicht die Fläche. Wird das Zielteil danach bewegt, bleibt das Ergebnis stehen. Das war vorher so und bleibt so. Folgen würde es nur mit einer gespeicherten Referenz, also einem neuen Feld im Format.

4. **Gewinde je Körper.** Scale rechnet die gespeicherten Gewinde jetzt mit dem Maßstab des eigenen Körpers um (#40476). Einen eigenen Test dafür gibt es nicht: Ein Gewinde bleibt nur bei einem Faktor erhalten, der praktisch 1 ist, und dann ist kein Unterschied messbar.

5. **Zwei Punkte an derselben Stelle: gespeichert wird der falsche (gehört in #40141).** `crates/ui-egui/src/snap_wake.rs` merkt sich die geweckten Punkte und findet sie nur nach der Lage wieder, nicht nach dem Körper. In der App nachgestellt (Stand `535db4fbf9`): Platte 40 x 30 x 10 am Ursprung, Pfosten 10 x 10 x 20 an der Ecke (20, 0, 10), dessen Kante genau auf der Mitte der oberen Vorderkante der Platte endet.
   - Pfosten ausgeblendet, Kantenmitte der Platte angeklickt, Pfosten wieder eingeblendet: Gespeichert wird die Kantenmitte der Platte. Fährt man vorher noch über die senkrechte Kante des Pfostens, steht im Feld weiter "Plate", gespeichert wird aber die Ecke des Pfostens.
   - Umgekehrt: Pfosten sichtbar, der Klick nimmt dessen Ecke, im Feld steht "Post". Gespeichert wird die Kantenmitte der Platte.
   - Solange nichts verändert wird, ist das Ergebnis gleich. Es weicht ab, sobald eines der Teile wandert.
   - Die Stelle ist in #40141, #40475, #40476 und #40626 wortgleich. Die Zeile, die einen Eintrag ersetzt, steht in älterer Form auch auf `main`.
   - Kleinster Fix, nicht gebaut: den Körper mitvergleichen. In `remember`: `retain(|(_, p)| !points.iter().any(|q| q.at == p.at && q.body == p.body))`. `snapped` bekommt den Körper dazu und nimmt nur Einträge mit gleicher Lage und gleichem Körper, ein leerer Name passt auf jeden. Aufrufer: `dialogs.rs` (drei Stellen), `dialogs_align.rs`, `dialogs_frame.rs`.
6. **Der Name eines Körpers bei zwei Platzierungen.** Replace Face sucht jetzt zuerst nach dem Namen in der Welt und erst dann nach dem eigenen. An anderen Stellen auf `main` gewinnt noch der erste Treffer mit einem von beiden: in `frames.rs` bei Move und Scale, dazu in `features_more.rs` und `features.rs`. Ob dort ein falsches Ergebnis möglich ist, habe ich nicht geprüft.

7. **Zu #40955 (Issue #40243): Cylinder und Cone** nehmen eine vorher gewählte runde Kante nicht. Ihr Feld heißt Face und bleibt dann leer, der Körper entsteht am Ursprung. Ein Klick auf die Kante bei offenem Fenster setzt sie seit #40135 auf deren Mitte. In der App gemessen (`cfde397820`, Stab mit Endmitte bei (40, 0, 20)): Kante zuerst gewählt ergibt die Basis (0, 0, 0), ein Klick bei offenem Fenster (40, 0, 20). Es ist nicht derselbe Fehler, weil das Feld keine Kante zeigt. Nicht geändert.

## Weitere Werkzeuge mit demselben Weg?

Verglichen wurde je Werkzeug dieselbe sichtbare Lage: das zweite Teil an Ort und Stelle gebaut, und an anderer Stelle gebaut und dorthin verschoben. Die Ergebnisse müssen gleich sein. Gemessen auf dem Nightly `0.72.0-nightly.20261225.242.1` per Befehl, mit der Wurzel, dem einen und dem anderen Teil aktiv.

- **Falsch:** Scale und Replace Face. Beide sind in #40626 behoben.
- **Richtig:** Extrude (To und From Object), Revolve (To Object), Hole (To Object), Thread (Up To), Loft zwischen zwei Flächen, Align (Fläche, Flächenmitte, Ecke), Move um eine Kante, Mirror an einer Fläche, Rectangular Pattern (To Object), Circular Pattern um eine Kante, Split Body und Split Face mit einer Fläche als Werkzeug.
- **Nicht betroffen:** Hole nimmt als Bezugskante keine Kante eines anderen Körpers. Draft nimmt als neutrale Ebene nur eine Ebene.
- **Nicht geprüft:** Shaft Spline mit Welle und Anfangsfläche an verschiedenen Teilen, Surface Trim, Surface Fillet und Surface Chamfer zwischen zwei Teilen.

## Zusammenführen

- **#39431** ändert in `replace_face` dieselbe Zeile (`crates/engine/src/cmd/features_more.rs`, Normale der Zielfläche). Beides muss bleiben: `target_face_normal` von dort und das Umrechnen der Ebene von hier.
- **#40468** ändert in `crates/doc/src/eval.rs` dieselbe Stelle von Scale. Beides muss bleiben: die Prüfung `placed_by_what_is_there` von dort und der Rahmen des ersten Körpers von hier. Der Konflikt besteht schon mit #40476.
- **#40135** und **#39755** ändern dieselben Stellen in `crates/ui-egui/src/dialogs.rs` (#39755 auch in `dialogs_auto.rs`) wie #40476. Die Konflikte stehen damit in #40476, #40626 und #40874.
- **#40874 und #40141** haben zusätzlich einen Konflikt in `crates/engine/src/tests/tube_under_a_fillet.rs`. Er kommt aus `main` (`a72450a30b`), das in #40874 schon drin ist, und nicht aus dem Code hier.

## Berichtigung im Issue #40625

Der Satz unter der Tabelle nennt eine um 30 mm verschobene Platte. Dort liegt der angeklickte Punkt (60, 0, 0) auf der Kante der Platte selbst, und x = 70 ist deren eigene Ecke. Als Beispiel taugt das nicht. Mit 10 mm ist die Platte frei, und der benutzte Punkt ist ebenfalls x = 70 (nachgemessen auf demselben Nightly). Richtig muss es heißen: "with the plate moved by 10 mm and the post left at (60, 0, 0), the point used is x = 70". In `issue-scale-other-part.md` ist es geändert.

## Berichtigung in den Formatvermerken

Beide Vermerke zu Scale sagten, 0.72.0 baue ein solches Design wie früher. Nachgemessen: 0.72.0 rechnet wie früher, bemerkt die Abweichung, warnt und behält den gespeicherten Körper. Der Satz ist in #40626 (`9849451363`) in beiden Dateien berichtigt, auch in `scale-about-placed-point.rs` aus #40476. Für #40476 allein habe ich deshalb keinen neuen Kopf gemacht.
