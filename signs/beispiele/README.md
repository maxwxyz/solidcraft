# Beispiele

Aufruf, im Ordner des Repositorys:

```bash
solidcraft-cli run signs/beispiele/01-minus-anzeige.json --results --json-out 01.json --save 01.sc
```

Die gespeicherte `.sc` danach in SolidCraft öffnen und die Klickfolge unten abarbeiten.

Alle Skripte habe ich mit `solidcraft-cli` aus `47d91ba1d8` unter Linux laufen lassen (eigener Build ohne Optimierung). In der installierten 0.72.0 auf dem Mac sind sie nicht geprüft. Die Klickfolgen im Fenster sind aus dem Code abgeleitet, nicht geklickt. Wo ein Name im Fenster abweicht, zählt das Fenster.

| Datei | Issue | Ergebnis meines Laufs |
|---|---|---|
| `01-minus-anzeige.json` | 01 | läuft durch. Vorschlagsliste: `-5 mm = -5.0000 mm`. Schwerpunkt `[-40, -25, -5]`, im Fenster zu prüfen |
| `02-minus-eingabe.json` | 02 | läuft durch. `−5 mm` und `－5 mm` gelten. `﹣5 mm`, `–5 mm` und `10–20 mm`: „unexpected“. `1e−3 mm`: „unknown parameter `e`“. Mit einem Parameter `e = 4 mm` ergibt `1e−3 mm` still 1 mm statt 0,001 mm |
| `03-zeichnung.json` | 03 | läuft durch. `-80.00` (Vorgabe), `−80,00` (`iso_129_1`), `−80` (`asme_y14_5`, mm), `-3.15` (Zoll), `-3 1/8` (Bruchzoll) |
| `03-zeichnung-iso.json` | 03 | läuft durch. Dasselbe Blatt mit Profil `iso_129_1`: `−80,00` |
| `03-blatt-pdf.png` | 03 | Ausschnitt aus dem PDF dieses Blatts im Vorgabeprofil: `-80.00` und `−0.05` nebeneinander |
| `04-andere-zeichen.json` | 04 | läuft durch. `45 deg = 45.0000 deg`, `needs a number between -1 and 1`, `1 when a <= b, else 0` |
| `04-meldung-plusminus.json` | 04 | scheitert mit Absicht im zweiten Schritt: `outside the range of a sketch (+-1000000000 mm)` |
| `04-klickfolge.md` | 04 | Klickfolge |
| `05-infozeichen.md` | 05 | Klickfolge für die Webfassung |

## Klickfolge zu 01, Minus in der Anzeige

`01.sc` öffnen. Für Bilder in der Ansicht nah heranzoomen, bei 100 % Skalierung ist der Unterschied zwischen `-` und `−` klein.

1. **Parameter:** Change Parameters öffnen. Spalte Wert: `-5.0000 mm` bei `neg`, `-45.0000 deg` bei `tilt`.
2. **Schnellmessung:** eine Ecke des Quaders wählen. Position mit drei negativen Werten.
3. **Eigenschaften:** Körper `Left`, Eigenschaften. Schwerpunkt `(-40.00, -25.00, -5.00) mm`.
4. **Skizze:** Skizze `NegativeDimensions` bearbeiten. Das Maß trägt `+0.1/-0.05`. Zeiger links unter den Ursprung bewegen, die Koordinaten am Zeiger sind negativ.
5. **Feld und Griff:** Extrusion auf ein Rechteck in einer neuen Skizze, Pfeil durch die Skizzenebene ziehen. Im Feld steht `-… mm`.
6. **Mischung auf einem Bild:** Draft Analysis auf den Quader mit schräger Zugrichtung. Die Zeilen der Farbskala haben `−`, die Richtung darüber `-`.

## Klickfolge zu 02, Eingabe

Zum Kopieren: `−` (Minus), `–` (Halbgeviertstrich).

1. `03.sc` öffnen, dann die Zeichnung. Ansicht bearbeiten, Winkel `−45` eintragen: Feld rot, OK gesperrt. Mit `-45` geht es.
2. Ein Maß bearbeiten, Versatz `−8 mm`: OK gesperrt, ohne Begründung.
3. Extrusion, Abstand `−5 mm` einfügen, dann Pfeiltaste nach oben: nichts passiert. Mit `-5 mm` zählt das Feld weiter.
4. Skizze mit zwei Maßen. Erstes Maß bearbeiten, `−5 mm` eintragen, dann das zweite Maß anklicken: Dessen Name wird an den Text gehängt. Mit `-5 mm` wird er ersetzt.
5. Parameter `t` = `1e−3 mm` anlegen: abgelehnt.

## Klickfolge zu 03, Zeichnung

1. `03.sc` öffnen, dann die Zeichnung `Untitled`. Unter der Ansicht steht `-80.00`, links daneben `30.00` mit `+0.20` und `−0.05`.
2. `03-zeichnung-iso.json` genauso ausführen und öffnen: `−80,00`. Das Profil lässt sich im Fenster nicht umstellen, ich habe dort keine Stelle gefunden, die es setzt.
