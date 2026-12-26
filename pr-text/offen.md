# Offene Punkte für 40634 (Issue 39296)

Branch `claude/canvas-straighten-photo`, Kopf `db0dfd1f60`.

## Angabe im Issue, die nicht passt

Das Issue nennt für das unbehandelte Foto Seiten von 42,1, 21,2, 30,9 und 22,7 mm. Aus den vier Ecken im selben Issue folgen bei 0,1 mm je Pixel 42,1, 21,2, 31,1 und 25,3 mm. Die ersten beiden stimmen, die letzten beiden nicht. Für die Änderung ist das ohne Belang, im PR-Text steht deshalb nur das gemessene Gesamtmaß.

Vorschlag: im Issue so lassen und bei Rückfragen darauf verweisen.

Alle anderen Sollwerte des Issues habe ich unabhängig nachgerechnet, sie stimmen.

## Entscheidungen, die ein Maintainer anders sehen kann

- **Bild wird abgeschnitten**, wo der Boden mehr als viermal so weit weg ist wie die hintere Rechteckseite. Ohne Grenze füllen wenige Pixel am Horizont fast das ganze Bild. Die Antwort warnt davor.
- **Die erste Seite wird waagerecht.** Das Rechteck bleibt an seiner Stelle auf dem Canvas, die Drehung des Canvas bleibt ebenfalls.
- **Während das Bild entsteht, ist der Canvas leer.** Bei einem Foto mit 12 Megapixeln waren das im nicht optimierten Testbau 1,4 s. Vorschlag: im PR mit dem Fenster dort eine Anzeige ergänzen.

## Nicht gelaufen

- Die App im Browser. Geprüft ist, dass alles für Wasm übersetzt, und ein Test nimmt den Weg ohne eigenen Thread.
- Die vollständigen Testläufe. Clippy über die Bibliothekstests, an denen dieser PR nichts ändert.
- Tests nach einem Merge mit `main`. Gegen `e0f9009c2c` gibt es keinen Konflikt.

## Commits

Auf dem Branch liegen neben dem ersten Commit mehrere mit `WIP:`. Ohne Force-Push bleiben sie stehen. Vorschlag: beim Mergen zusammenfassen (Squash).
