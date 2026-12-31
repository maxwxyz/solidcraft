# Vorher-Bilder zu 40332 (Release v0.78.0)

`bilder.py` macht beide Bilder in einem Lauf, Fenster 1280 x 720, englische Oberfläche, neuer leerer Entwurf. Aufruf und Voraussetzungen stehen oben im Skript.

| Datei | Was zu sehen sein soll |
|---|---|
| `1-message.png` | Skizze „Panel“ von oben, rechts unten die Meldung zum abgelehnten Cell Grid: `size` must be at least 0.001 mm, not `-6 mm`. Vorher steht dort der kurze Bindestrich, nachher das Minuszeichen. |
| `2-panel.png` | Zeichnung mit gewähltem Maß, rechts das Panel „Dimension“: Offset `-12.5 mm`, Upper limit `-0.1`, Lower limit `-0.25`, vorher mit Bindestrich. |

Der abgelehnte Befehl im ersten Schritt ist Absicht. Das Skript lief mit dem Bau von c7a5c1086a, mit v0.78.0 habe ich es nicht ausprobiert. Öffnet sich dort das Panel „Dimension“ nicht, liegt die Zeile „Dimension 1“ im Browser an einer anderen Stelle als (129, 399); dann diesen Klick anpassen.

Die Nachher-Bilder liegen in `pr-pictures/40332/after/`.
