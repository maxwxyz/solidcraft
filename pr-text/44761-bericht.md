# PR 44761 (#44750): Bericht zu den zwei Hinweisen

Auf Bitte des PR-Managers nichts geändert: bherbruck hat a4e711df963b65f3f2d6d02d57bb9e83b1f3ab72 freigegeben und beide Hinweise selbst geprüft. Von mir gibt es dazu keinen Commit. Ein Entwurf lag nur im Arbeitsbaum und ist nicht veröffentlicht.

## 5101931480 trifft zu, das sollte bherbruck wissen

Beispiel: Block x 0 bis 30, Oberseite z = 15. Darüber ein Regal ab z = 25, nur über x 35 bis 50. Linie von x = 5 bis 45 auf z = 15, Dicke 4, Direction Normal, ohne Depth.

| Stand | ohne Flip | mit Flip |
|---|---|---|
| 0.77.0 (eigener Bau) | Streifen unter der Linie, falsche Seite | Wand bis zum Regal |
| Seitenwahl wie in a4e711df96 | abgelehnt: „the rib curves do not face a body along the sketch normal (give a depth)“ | Wand bis zum Regal |

Es geht also kein richtiges altes Ergebnis verloren. Die Ablehnung ist aber neu, obwohl oben eine Fläche liegt. Umgehung: Flip einschalten.

Der Test dafür lief auf einem Probestand aus beiden PRs und den Entwürfen. Die Seitenwahl von a4e711df96 war dort über einen Schalter eingestellt. Auf a4e711df96 allein lief er nicht.

Mögliche Korrektur, falls gewünscht (im Entwurf bestand der Test damit für Rib und Web, mit und ohne Flip und für die gespiegelte Kopie): Hat die gewählte Seite keine Fläche und die andere schon, nimmt die Wand die andere. Mit Flip und ohne Depth bleibt sie auf ihrer Seite, damit gespeicherte Entwürfe gleich bleiben. Der Pfeil im Fenster zeigt in diesem seltenen Fall weiter zur Seite mit den meisten Berührungen, weil `canvas/rib.rs` nur zählt.

## 5101931473 trifft als Aufbaufrage zu

Die Schleife rechnet Strahlanfänge und Mittelpunkte in `crates/doc/src/eval_more.rs`. Nach den Schichtregeln gehört das nach `cad-geom`. Am Ergebnis ändert es nichts. `cargo xtask app-geometry` meldet es nicht.

## Je Hinweis ein Satz

- 5101931480: Confirmed: with Direction on Normal and no Depth, a line that touches a body over most of its length is refused although the other side has a face to run to; turning on Flip builds the wall.
- 5101931473: Correct by the layer rules, but only a matter of where the code lives; the result is the same.
