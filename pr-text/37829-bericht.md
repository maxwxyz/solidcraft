# Bericht zu Issue 37829 (Entwurf 45838)

Code-Commit: `8d5c27a9541241dc06b198f4b3f37888dfd368ab`, fünf Commits auf dem Claim `b741f54ef3484f5d31a81bdc70849119a77c2864`. Der PR-Zweig lässt sich per Fast-Forward auf diesen Commit setzen. Er enthält keine Dateien aus `pr-text/`.

## Punkte des Issues

- [x] Auswahl auf dem Quellnetz und am eingefügten Ort: Klick, Pinsel, Fenster; Erweitern über Nachbarschaft, Winkel, Toleranz, ganze Gruppe; hinzufügen und abziehen; sichtbar oder durchgehend; Anzahl mit verdeckten Dreiecken. Gearbeitet wird auf den Dreiecken des Netzes, nicht auf Anzeigestufen.
- [x] Hervorheben je Gruppe mit Legende und Zeichen ohne Farbe (Nummer, `#`, `?`, Kanten der Dreiecke), ausgeschlossene und nicht zugeordnete Dreiecke, Sprung zur größten Abweichung.
- [x] Teilen, Verbinden, facettiert lassen; Angabe der gemeinsamen Kanten nach der Änderung; Verbinden über eine scharfe Kante wird mit Abweichung und Winkel abgelehnt.
- [x] Erhalt über Undo, Öffnen und Bearbeiten; bei geänderten Dreiecken Ablehnung statt falscher Zuordnung; dasselbe über `mesh.groups` und `mesh.convert` mit Ein- und Ausgabeschema.
- [x] Abnahme: Platte mit Bohrung ⌀6 und Ecke R3, Bohrung geteilt und wieder verbunden, beide bleiben getrennt; berührende Ebenen, dünne Platte, verschobene und gedrehte Kopie, umsortiertes Netz; Abbrechen lässt die Konstruktion unverändert.

Es fehlt kein Abnahmepunkt.

## Gelaufen

Zahlen stehen in `37829.md` unter Validation. Alle genannten Läufe sind am Ende grün. Unterwegs gefundene Fehler sind behoben, zuletzt ein Test, dessen Hilfsfunktion `oneOf` im Schema nicht auswertet.

## Nicht gelaufen

- Die übrigen Integrationstest-Programme von engine und ui-egui wurden nicht gebaut, sondern nur mit Clippy übersetzt (Plattenplatz). Der volle Testbau ist damit nur für die Bibliothekstests und das Programm `integration` der engine erfolgt.
- Ganze Testreihe, Windows, macOS, Browser. ui-kit ist unverändert, daher keine ui-kit-gallery.

## Zu wissen

- Die gespiegelte Anpassungsbibliothek ist unverändert, die Zuordnung kommt über ihre vorhandene Schnittstelle aus demselben Lauf.
- Beim umsortierten Netz findet die gespiegelte Bibliothek die R3-Ecke in zwei Gruppen. Sie lassen sich verbinden.
- Die Ablehnungstexte nennen Längen in mm, auch in Zoll-Konstruktionen, wie die übrigen Meldungen der Netzbefehle. Die Liste und die Ansicht zeigen die Einheit der Konstruktion.
- Die neuen Ablehnungstexte sind in den acht Pflichtsprachen übersetzt, sonst erscheinen sie englisch. Der Test über alle Sprachen berücksichtigt das.
- Die Liste der Ergebnisse in Formularen schrumpft im kleinen Fenster nicht mehr auf den Kopf. Das gilt auch für Interferenz und Kontaktkollisionen.
- `timeline.redefine` nimmt jetzt auch Convert Mesh an. Das braucht das Bearbeiten einer gespeicherten Umwandlung.
- Vorher-Bilder: Der Download des Releases 0.79.0 ist hier gesperrt, sie stammen deshalb aus einem eigenen Bau des Basisstands (Version 0.79.0).
- Überschneidung mit PR 41217, nichts daraus übernommen: `cmd/mesh.rs`, `cmd/mod.rs`, `schema/mesh.rs`, `tests/mesh_convert.rs` (engine), `gate.rs`, `control_job.rs`, `lib.rs`, `tools.rs` (Fenster), `files.md`, `EXEMPT`. Meist benachbarte Einträge in Listen.
- Mein unoptimierter Bau des Basisstands stürzt beim Umwandeln mit Stapelüberlauf ab, weil Hüllfunktionen ohne Optimierung je etwa 50 KiB kopieren. Für ein Release ist das nicht belegt, deshalb kein Issue-Text.
