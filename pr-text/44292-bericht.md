# Bericht zu PR 44292 (Zweig `claude/blind-hole-rear-recess`)

**Commit zu den sieben Hinweisen:** `@@SHA92B@@`, ein Commit direkt auf `5bf913ac57f26f4fa4c3ff878c8db26b76883de0`.

**Darauf derselbe Inhalt wie für 44056:** `@@SHA92C@@`, eigener Commit. Kein Merge zwischen den beiden Zweigen, kein Merge von `main`, nicht auf den PR-Zweig gepusht. Beide liegen in der Geschichte von `claude/charming-meitner-h28kun`.

Die Bot-Kommentare selbst konnte ich nicht lesen, die Sitzung hat auf `tangency-labs/solidcraft` keinen Zugriff (HTTP 403). Gearbeitet habe ich nach den Kurzfassungen im Auftrag und nach dem Code.

## Je Hinweis

- **5094208626, Kegelsenkung tiefer als die Bohrung:** trifft zu, behoben. Die Wand wird am breitesten Halbmesser der Bodenfläche geprüft, nicht mehr nur an dem der Bohrung.
- **5094208632, Rückseitentasche schneidet in eine andere Bohrung:** trifft zu, behoben. Alle Werkzeuge einer Bohrung mit mehreren Punkten werden gegeneinander geprüft, ebenso die Kopien von Muster und Spiegelung untereinander und gegen die ursprüngliche Bohrung. Bleibt zu wenig Material, wird mit Grund und Maßen abgelehnt.
- **5094208663, Zahl ohne Einheit in Zoll:** trifft zu, behoben, in den Feldern, im Schnittbild und im Umriss beim Verschieben.
- **5094208656, fehlender Sitztyp:** trifft zu, behoben. Eine durchgehende Bohrung mit fester Tiefe, die einen der beiden Sitze hat, bietet wieder beide an.
- **5094208648, Schema für `cb_angle`:** trifft zu, behoben. `null` und leerer Text sind erlaubt wie im Befehl. Für `cs_angle` erlaubt das Schema jetzt `null`, wie der Befehl.
- **5094208639 und 5094208641, Geometrie:** verschoben. Die Formeln stehen in `cad_geom::axis_geom`, die Prüfungen am Körper in `crates/kernel/src/hole_walls.rs`.

## Grenzen

- Kopien gegen die ursprüngliche Bohrung werden nur geprüft, wenn zwischen Bohrung und Muster kein Körper verschoben oder übertragen wurde. Sonst liegt die ursprüngliche Bohrung nicht mehr dort, wo ihre Maße es sagen.
- Eine Bohrung mit fester Tiefe ohne Sitz bietet weiter nur None und Recess an. Ob sie auf der Gegenseite herauskommt, weiß das Fenster vorher nicht.

@@PRUEF92@@
