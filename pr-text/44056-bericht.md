# Bericht zu PR 44056 (Zweig `claude/counterbore-draft`)

**Commit:** `@@SHA56@@`, ein Commit direkt auf `a5ba53da5dde561b6d6df703e8dc983a7b7ce889`. Kein Merge, kein Rebase, nicht auf den PR-Zweig gepusht. Er liegt in der Geschichte von `claude/charming-meitner-h28kun`.

**Derselbe Inhalt für 44292:** `@@SHA92C@@`, eigener Commit auf dem Stand von 44292.

Die Bot-Kommentare selbst konnte ich nicht lesen, die Sitzung hat auf `tangency-labs/solidcraft` keinen Zugriff (HTTP 403). Gearbeitet habe ich nach den Kurzfassungen im Auftrag und nach dem Code.

## Je Hinweis

Die gemeinsame Ursache der ersten drei: Bei einer Bohrung mit `measure_from: position` zählt die gespeicherte Tiefe ab der Position. Der Schnitt zählt ab der Eintrittsfläche. Bei schräger Wand hängt die Weite an der Mündung von dieser Tiefe ab. Den Unterschied liefert jetzt eine Funktion, `hole_entry_shift` in `crates/doc/src/eval.rs`. Alle drei Stellen fragen sie.

- **5094328687 (Major), Lesebereich im Cache:** trifft zu, behoben. `hole_reads` und die gleiche Rechnung für Skizzenpunkte (`hole_axis_reads`) nehmen die Mündung, wie sie geschnitten wird.
- **Dazu gefunden, gleiche Funktion:** `hole_reads` ließ den Sitz auf der Gegenseite ganz weg. War er viel breiter als die Bohrung, fehlte ein Nachbarkörper ebenso. Auch behoben.
- **5094328692, gemeldeter Durchmesser an der Mündung:** trifft zu, behoben. `hole_drilled_in` bekommt das Modell vor der Bohrung und zählt ab der Eintrittsfläche. `hole_drilled_with` hat kein Modell und nennt für diesen einen Fall keine Mündung mehr statt einer falschen.
- **5094328695, Anzeige im Fenster:** trifft zu, behoben, auch für den Umriss beim Verschieben. Wird die Bohrung im Fenster neu auf eine Fläche gesetzt, zählt die Tiefe ab dort, wie OK es macht. Bei anderen Skizzenpunkten als beim Öffnen steht keine Mündung da, weil sie erst nach dem Rechnen feststeht.
- **5094328701, naher Durchmesser in Zoll:** trifft zu, behoben. Eine Zahl ohne Einheit gilt in der Einheit der Konstruktion, im Feld, im Schnittbild und im Umriss.
- **5094328710, Zuschlag für den Schraubenkopf auf der Gegenseite:** trifft zu, behoben. Edit Feature merkt sich, ob der Kopf den Sitz bestimmt hat. Der Zuschlag gilt nur, solange Schraube, Kopf und Durchmesser unverändert sind, wie beim nahen Sitz.
- **5094328684, `hole_callout.rs:1656`:** nicht geändert, siehe unten.

## Warum 5094328684 bleibt

- Die beiden Sitze einer Bohrung werden dort nicht vermengt. Die Flächen der Gegenseite heißen `far_cbore:` und `far_csink:` und werden schon in `hole_callout.rs:1611` bis `1619` übergangen.
- Es bleibt der Fall zweier Bohrungen, die von gegenüberliegenden Flächen kommen, etwa durch Spiegeln. `bore_copies::relate` (`crates/feature-holes/src/bore_copies.rs:147`) nimmt einen Kegel als Zylinder mit dem Halbmesser der Mündung. So war es für Kegelsenkungen schon vorher.
- Falsch wird das nur, wenn die Tiefen beider Sitze zusammen größer sind als die Platte dick ist und die Mündungen sich in der Draufsicht überdecken. Dann lehnt die Beschriftung das Zählen mit Grund ab. Eine falsche Anzahl schreibt sie nicht.
- Genau wird es erst mit zwei Halbmessern je Wand. Das ändert den öffentlichen Typ `Bore`, die Vorauswahl der Paare und das Verhalten aller Kegelsenkungen. Das ist keine kleine Änderung und gehört in einen eigenen PR.

@@PRUEF56@@
