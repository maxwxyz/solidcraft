# Bericht zu PR 44292 (Zweig `claude/blind-hole-rear-recess`)

Drei Commits direkt auf `5bf913ac57f26f4fa4c3ff878c8db26b76883de0`, jeder auf dem davor:

| Commit | Inhalt |
| --- | --- |
| `272f35f0ab697ce7c8eb7ec643ee8a5c379cd399` | die sieben Hinweise. Lässt sich allein übernehmen |
| `3e6b16319e85ca343f76b06dc7f34cb0409908a6` | derselbe Inhalt wie der erste Commit für 44056 (bherbrucks Pflichtpunkt b, der Zoll-Teil steckt hier schon im ersten Commit) |
| `706f684e84b14273f0b92508fb24b307cc12ebab` | derselbe Inhalt wie der zweite Commit für 44056 |

Kein Merge zwischen den beiden Zweigen, kein Merge von `main`, kein Rebase, nicht auf den PR-Zweig gepusht. Alle drei liegen in der Geschichte von `claude/charming-meitner-h28kun`.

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

## Geänderte vorhandene Testzeilen

- `a_blind_holes_far_side_is_a_recess_that_says_how_deep_it_is` (`crates/ui-egui/src/dialogs.rs`): Für eine durchgehende Bohrung mit fester Tiefe und Senkung auf der Gegenseite erwartet der Test jetzt die Auswahl `[0, 1, 2, 3]` statt `[0, 1, 3]`. Die alte Zeile schrieb den Fehler aus 5094208656 fest. Eine Prüfung ist dazugekommen.
- `counterbore_wall_angle_shows_what_the_mouth_opens_to_and_reopens` (gleiche Datei): Die Hilfsfunktion `mouths` nutzt jetzt eine gemeinsame `texts`, die Erwartungen sind dieselben. Dazu kommt der Zoll-Fall.

## Geprüft (auf `706f684e84`)

- `cargo fmt` und Clippy mit `-D warnings` und `--all-targets` für `cad-geom`, `solidcraft-kernel`, `solidcraft-doc`, `solidcraft-engine` und `solidcraft-ui-egui`: sauber.
- `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `ui-text-ids`, `raw-files`: ohne Befund.
- Tests nach Namensteil:

| Crate | Tests | Ergebnis |
| --- | --- | --- |
| `cad-geom` | `axis_geom` | 14 bestanden |
| `solidcraft-kernel` | `hole_walls` | 4 bestanden |
| `solidcraft-doc` | `hole` | 228 bestanden, 4 ausgelassen |
| `solidcraft-engine`, integration | `hole` | 534 bestanden, 1 gescheitert |
| `solidcraft-engine`, lib | `hole` | 1025 bestanden, 3 ausgelassen |
| `solidcraft-engine`, lib | `schema::` | 437 bestanden |
| `solidcraft-engine`, lib | `cmd::sheet` | 954 bestanden, 1 ausgelassen (nur mit dem ersten Commit) |
| `solidcraft-engine`, lib | `hostile_params` | 12 bestanden (nur mit dem ersten Commit) |
| `solidcraft-ui-egui` | `hole` | 400 bestanden, 2 ausgelassen |
| `solidcraft-ui-egui` | `counterbore` | 12 bestanden |

- Der gescheiterte ist `sheet_3d_first::check_2_a_closed_tube_is_whole_with_a_warning_and_unfolds_once_slit`. Er steht mit demselben Wert (36.249,14 mm³) in `tests/KNOWN_FAILING_TESTS` und hat mit der Änderung nichts zu tun.
- Vier der 534 (`thread_engagement`) brachen im ersten Lauf ab, weil neben einem Build unter 256 MB Speicher frei waren. Einzeln wiederholt bestehen sie.
- Nach diesen Läufen habe ich nur noch zwei Stellen in neuen Tests geändert, die Clippy bemängelt hat (`hole_walls.rs`, `hole_matrix_tests.rs`). `hole_walls` und die Tests mit `recess` liefen danach noch einmal: 4 und 20 bestanden.
- Jeder neue oder erweiterte Test eines Fehlers scheitert ohne die Korrektur, und zwar an dem Fehler, den er abdeckt. Dafür habe ich einen Stand mit abgeschalteten Korrekturen gebaut und die zehn Tests dort laufen lassen. Die Tests in `cad-geom` und `hole_walls.rs` prüfen neue Funktionen, für sie gibt es kein Vorher.

## Nicht gelaufen

- Der erste und der zweite Commit jeweils allein mit Clippy.
- Die vollständigen Testläufe, der wasm-Bau und `cargo xtask ci`.
- Neue Bilder. Die Auswahl der Gegenseite hat in einem Fall einen Eintrag mehr, sonst sieht das Fenster gleich aus.
