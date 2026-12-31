# 44441: Bericht zu den acht Bot-Hinweisen

Zwei Commits auf `1f60100edea0a3baec2399526f39ecc3ebd3801a`:

1. `8db0e310b717113fea8fbf4d640290ab67e85b26`: die acht Korrekturen mit ihren Tests.
2. `1fb2dd92cf3539630e542c5f0546ddc3a5d45eff`: nur `revolve_manipulator_tests.rs`. Der neue Griff-Test aus dem ersten Commit ließ sich nicht übersetzen (privater Import von `Sel`), und danach lag sein Griff außerhalb des Fensters, weil die Ansicht nur die 5 mm lange Skizze einrahmte. **Ohne diesen Commit bauen die Fenstertests nicht**, er muss mit auf den PR-Zweig.

Beide sind nur über den Sitzungszweig `claude/amazing-pascal-vao3wl` erreichbar. Nicht auf den PR-Zweig gepusht.

Alle acht Hinweise treffen zu.

| Nr. | Hinweis | Was gemacht wurde | Test |
|---|---|---|---|
| 1 | 5097820457, `document.rs` | Bestätigt: Mit dem alten Stand brechen Revolve und Sweep nach dem Löschen des ersten Rechtecks mit `unknown profile 1 of Path` ab. Beide Bedingungen lauten jetzt `thin.as_ref().is_none_or(\|t\| t.outline)`. | `an_outline_wall_keeps_its_area_when_an_earlier_one_is_deleted` |
| 2 | 5097820500, `dialogs_wall.rs` | Die Skizze der Auswahl gilt zuerst. Eine Auswahl aus zwei Skizzen wird abgelehnt, auch eine ganze Skizze zusammen mit einer Kurve einer anderen. Die bearbeitete Skizze gilt nur, wenn die Auswahl keine nennt. Betrifft alle drei Fenster, auch Extrude. | `a_wall_moves_to_the_sketch_of_the_curve_picked_in_its_place` |
| 3 | 5097820465, `eval.rs` | Bestätigt: `wall:l1:end+l2:start` gegen `wall:l2:start+l1:end`, bei Extrude und Revolve. Die Endpunkte werden vor dem Verbinden sortiert. | `a_rounded_corners_name_does_not_follow_the_order_of_the_picks` |
| 4 | 5097820471, `thin.rs` | Rundes Ende und Füllfläche der Ecke liegen jetzt als `round_strip_end` und `corner_fill` in `cad-geom` (`loop_corner.rs`), die Mindestlänge ist ein Parameter von `side_round`. Für Punkte wird das vorhandene `junction::point_along` benutzt. | drei neue Tests in `loop_corner.rs`; die Rechnung bleibt gleich, die bestehenden Wandtests sichern das ab |
| 5 | 5097820475, `canvas.rs` | Die Endpunkte kommen aus `junction::point_along`. | bestehender Griff-Test |
| 6 | 5097820484, `canvas.rs` | Bei einer ganzen Skizze steht der Winkelgriff auf der ersten Kurve der Wand, nie auf der eigenen Achslinie. Welche Kurven das sind, sagt dieselbe Funktion wie im Befehl (`thin_wall_curves`). | `the_angle_handle_of_a_thin_wall_of_a_whole_sketch_stands_on_its_curve` |
| 7 | 5097820491, `dialogs_wall.rs` | `set_thin` wird beim Bearbeiten immer aufgerufen, an oder aus. | `editing_a_solid_after_a_remembered_wall_takes_areas_and_faces` |
| 8 | 5097820507, `solid.revolve.md` | Der Satz nennt jetzt die Zeichenrichtung, mit beiden Fällen: nach unten gezeichnet 8 bis 10 mm, nach oben 10 bis 12 mm. | nur Text |

## Zu Hinweis 1: Extrude

Der Fehler besteht dort schon ohne diesen PR. Er ist als 44879 angelegt und wird im Entwurf 44881 behoben, hier ist Extrude nicht angefasst.

## Zu Hinweis 3: gespeicherte Namen

Die Namen runder Ecken gibt es erst seit 44054. Namen, deren Kurven in anderer Reihenfolge gewählt wurden, ändern sich also nur in Designs aus Entwicklungsständen seit 44054. Wände mit eckigen Enden und Gehrungen haben keine solchen Namen, für sie ändert sich nichts.

## Gelaufen

- `solidcraft-ui-egui`, Fenstertests mit `thin`, `extrude`, `revolve`, `sweep`, `wall` oder `handle` im Namen: 273 bestanden, einer gescheitert (der Griff-Test, Ursache siehe oben). Nach dem zweiten Commit `revolve_manipulator_tests` erneut: alle bestanden, auch dieser. Die Test-Crate war dafür verkleinert (die übrigen Testmodule abgeschaltet, sonst reicht der Speicher nicht), der Programmcode war vollständig.
- cad-geom `loop_corner`: 16 bestanden.
- `solidcraft-sketch`, Tests mit `thin`: 78 bestanden, 1 ignoriert.
- Engine-Integrationstests `thin_extrude`: 40 bestanden (38 vorher und 2 neue).
- `xtask layers`, `app-geometry`, `lists`: bestanden. `rustfmt` und `cargo fmt` für cad-geom: sauber.
- Gegenprobe mit der alten CLI für die Hinweise 1 und 3, Ergebnis in der Tabelle.
- Voller Testbau auf `1fb2dd92cf`, ohne abgeschaltete Testmodule: `cargo clippy --all-targets -- -D warnings` für `solidcraft-sketch`, `solidcraft-doc`, `solidcraft-engine` und `solidcraft-ui-egui` sauber, cad-geom (alle Ziele) ebenso. Der erste Anlauf brach wegen Speichermangel ab (über 13 GB), mit einer Auslagerungsdatei im Container lief er durch.
- `solidcraft-doc` und `solidcraft-engine`, alle Tests mit `thin`, `revolve` oder `sweep` im Namen, ebenfalls auf `1fb2dd92cf` und mit allen Modulen: **1226 bestanden, 0 gescheitert, 6 ignoriert**.

| Teil | Bestanden | Ignoriert |
|---|---|---|
| `solidcraft-doc`, Bibliothek | 112 | 1 |
| `solidcraft-engine`, Bibliothek | 817 | 5 |
| `solidcraft-engine`, `integration` | 295 | 0 |
| `solidcraft-engine`, `step_export_regressions` | 2 | 0 |

## Nicht gelaufen

- Fenstertests außerhalb der genannten Auswahl, Tests von `doc` und `engine` ohne `thin`, `revolve` oder `sweep` im Namen, wasm, `cargo xtask ci`.

## PR-Beschreibung: was sich ändert

- Commit unter Validation: `1fb2dd92cf`.
- `thin_extrude_tests`: aus "12 new, 38 passed" wird "14 new, 40 passed".
- Fenstertests: aus "3 new" wird "6 new".
- Der Satz zu Outside nennt die Zeichenrichtung (Hinweis 8).
- Neu zu nennen: Auch in Extrude werden Auswahlen aus zwei Skizzen abgelehnt; Namen runder Ecken hängen nicht mehr von der Reihenfolge der Auswahl ab.

## Offen: das T aus 44054

Der Fehler am T (44054, Commits `18681349922d` und `77ad1ee2e06f`) steckt auch in diesem Zweig, hier in dem Zweig von `union_wall`, der `round_strip_end` benutzt. Beim Zusammenführen mit einem main, das 44054 enthält, gibt es dort voraussichtlich einen Konflikt: Die Bedingung `!stays_straight()` muss vor den Aufruf von `round_strip_end`. Hier ist das nicht eingebaut.
