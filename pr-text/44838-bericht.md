# PR 44838 (#36650): Bericht zu drei Hinweisen von CodeRabbit

- **Commit:** `d7dc81f9cab912c991d3ad6a5fba175028807fe1`, ein Commit direkt auf `634d90020de3b5072478ee4e1e0d74643bfe0976`. `claude/section-walk` ist unverändert und lässt sich mit Fast-forward darauf setzen. `main` ist nicht eingemischt.
- **Wo er liegt:** auf `claude/loving-hamilton-shpye4`, dort nur erreichbar gemacht. Seine Dateien sind im Sitzungszweig nicht übernommen.
- **Ergebnis:** Alle drei Hinweise treffen zu und sind behoben.

## Answers per finding

| Finding | Applies | Answer |
|---|---|---|
| 5101797337 | yes | Fixed: Apply now keeps the step for the next cut, in the open window and in the remembered dialog values, while the start, the end and everything else about the kept cut are cleared. |
| 5101797341 | yes | Fixed: Step Through now reads a blank Distance as 0, as the cut itself does, so Play and the step buttons go on from there. |
| 5101797348 | yes | Changed: both cuts lie on origin planes, so the tests now read the Z and X of their origins directly and compute no dot product. |

## Tests

Auf `d7dc81f9ca`:

| Prüfung | Ergebnis |
|---|---|
| `solidcraft-ui-egui --lib`, Filter `section dialogs walk motion tool_form` | 2368 bestanden, 0 fehlgeschlagen, 4 ignoriert |
| Clippy `--all-targets -D warnings` für `solidcraft-ui-egui` (die einzige geänderte Crate) | sauber |
| `cargo xtask lists`, `ui-containers`, `app-geometry`, `mesh-decisions`, `layers`, `ui-text-ids`, `maths-copies`, `cargo fmt --check` | bestanden |

**Gegenprobe** (die neuen Tests mit dem Code von `634d90020d`, Filter `section_browser_tests walk`): 109 bestanden, 2 fehlgeschlagen, nämlich genau die beiden neuen:

- `apply_keeps_the_step_for_the_next_cut` (5101797337): Step on bewegt den Schnitt nach Apply nicht, weil die Schrittweite fehlt.
- `stepping_goes_on_from_a_blank_distance` (5101797341): Play bleibt bei leerem Distance stehen. Der erste Teil des Tests, Step on bei Start 0, besteht auch mit dem alten Code, weil dort Start und leeres Feld beide 0 sind.

Der dritte Hinweis betrifft nur Tests, dafür gibt es keinen eigenen.

## Beschreibung

`pr-text/36650.md` nennt den neuen Commit und die neuen Zahlen. Ein Satz ist genauer: "The step is kept for the next cut after Apply, and in a new window when dialog values are remembered."

## Was nicht gelaufen ist

- Der vollständige UI-Testlauf, `cargo xtask ci`, der Browser-Bau, Windows und macOS.
- Im laufenden Programm habe ich die Korrekturen nicht noch einmal bedient. Die Bilder stammen von `634d90020d`, am Aussehen ändert sich nichts.
