# Bot-Hinweise zu PR 44988: Stand

Basis: `b994312a2cc4f4be97bb7dac8a930f5e276bd91f`, ohne main. Kopf der Korrekturen: `603961e4af941434e6f3a399593c7f39085e07aa`, acht Commits. Die sieben aus dem Zwischenstand sind unverändert, dazu kam nur die Umformulierung einer Zeile auf Hinweis von Clippy.

## Major

### 5112039903, Komponentenwechsel: trifft zu, und an mehr Stellen als genannt

Commit `1c662a2829c51a61620cabb1cf8757fc737f5cf1`.

Punkt und Achse eines gemerkten Trägheitsmoments stehen in den Koordinaten der Komponente des zuerst gemessenen Körpers. Nicht nur `component.move_features`, auch Körper verschieben, Extrahieren in eine verknüpfte Datei, Ersetzen durch eine Verknüpfung, Verknüpfung lösen und das Wiederkommen eines wartenden Körpers nach „Update links“ haben die Komponente gewechselt und den Punkt nicht umgerechnet. Als Parameter wird vor dem Schritt gemessen, der den Körper verschiebt; dort gilt noch der alte Ort, auch das ist berücksichtigt. Liegt die Konstruktionsachse oder Kante in einer anderen Komponente, misst die Liste weiter dort; als Parameter nennt die Zeile den Grund, statt eine falsche Zahl zu liefern.

Dabei gefunden: Schaltet eine Verknüpfung auf „Komponenten der Datei behalten“ um (oder zurück), blieb die gemerkte Messung an der bisherigen Komponente hängen. Mit behoben.

Tests: `a_kept_inertia_about_a_fixed_axis_stays_when_its_body_changes_component`, `a_kept_inertia_about_an_axis_left_in_another_component_is_no_parameter`, `a_kept_inertia_about_a_fixed_axis_goes_into_a_link_and_back`, `a_waiting_inertia_about_a_fixed_axis_comes_back_where_it_was`. Ohne die Korrektur scheitern alle vier (zum Beispiel 412386,67 statt 10466,67 g·mm² nach `component.move_features`).

> Fixed: the point and the axis now go with the body into its new component, also for moved bodies, for components that become a link and for links that are broken or read again.

### 5112039875, unterdrückte Vorkommen einer Konfiguration: trifft zu

Commit `1afd7abd27f8f8664dd19f0151cacc11dad0b40e`. Die ausgelassenen Vorkommen gehören jetzt zu dem, womit ein gemerkter Wert verglichen wird.

Test: `a_kept_mass_in_use_follows_the_placements_a_configuration_leaves_out`. Ohne die Korrektur 125,6 g statt 62,8 g.

> Fixed: the placements a configuration leaves out are part of what a kept value is compared with, so its number follows the configuration.

### 5112039863, verschobene Körper: trifft zu

Commit `bb973edccc30f0d0da266bc78f321c884a33f440`. Als Parameter wurden Körper dort gemessen, wo sie erzeugt wurden, nicht dort, wo ihre Komponente sie hat. Ändert sich nur dieser Ort, wird jetzt auch neu gemessen.

Tests: `a_parameter_measures_bodies_where_their_component_has_them` (ohne die Korrektur Abstand 0 statt 10 mm, das Feature mit dem Wert scheitert) und `a_kept_inertia_goes_with_a_body_that_was_moved_in_its_component` (nachträglich ergänzt, ohne die Korrektur nicht gelaufen).

> Fixed: a parameter now measures each body where its component has it, as the list does, and measures again when only that place changes.

## Minor und Trivial

| Hinweis | Trifft zu | Commit | Test |
|---|---|---|---|
| 5112039857 Umbenennen, `2Balance.x` | ja | `9cd171097d` | Zeilen im vorhandenen Umbenennungstest in `expr.rs` |
| 5112039868 aus der Masse genommene Körper | ja | `9cd171097d` | `a_kept_value_in_use_has_no_number_once_its_body_is_left_out` |
| 5112039884 ungelesene Eingaben, alle Namen | ja | `9cd171097d` | `a_kept_centre_an_unread_input_uses_keeps_its_name` |
| 5112039891 `Balance.x` in Texten | ja | `9cd171097d` | `a_text_shows_the_coordinates_of_a_kept_centre` |
| 5112039896 gemessene Komponente ersetzt | ja | `a5c5458275` | `a_measured_component_is_the_one_that_replaces_it` |
| 5112039921 Art der Konstruktionsgeometrie | ja | `a5c5458275` | `an_inertia_is_kept_about_construction_geometry_of_the_kind_asked_for` |
| 5112039928 Grenze von 64 Schritten | ja | `a5c5458275` | `a_value_is_measured_after_its_earliest_step_past_many_holes` |
| 5112039936 Konstruktionsachse beim Überspringen | ja | `a5c5458275` | `an_inertia_about_a_construction_axis_is_measured_after_the_axis` |
| 5112039943 Escape bei gedrückter Beschriftung | ja | `d10542133a` | `escape_after_the_press_on_a_kept_callout_leaves_measure_open` |
| 5112039950 Satz in der Anleitung | ja | `d10542133a` | keiner, nur Text |
| 5112039913 Reichweite des Winkelbogens | ja, Schichtregel | `40ffae55a2` | Tests in `cad-geom` |
| 5112039845 Volumenmittelpunkt | ja, Schichtregel | `40ffae55a2` | Tests in `cad-geom` |
| 5112039836 Attribution der Texte | nicht bearbeitet | | übernimmt der PR-Manager |

Zu 5112039913 und 5112039845: `.agents/skills/solidcraft-layers/SKILL.md` verlangt es wörtlich („Anything computed from coordinates …, even one dot product or square root“). Deshalb umgesetzt. Die Zahlen bleiben gleich.

Antwortsätze:

- 5112039857: Fixed: a renamed coordinate keeps the number before it apart, as other names do.
- 5112039868: Fixed: these values now follow which bodies are left out of the mass.
- 5112039884: Fixed: every name of the kept value is checked, not only the one typed.
- 5112039891: Fixed: a text accepts the coordinates of a kept centre, all three alike.
- 5112039896: Fixed: a measurement of a whole component stays with the component that replaces it.
- 5112039921: Fixed: a construction point must be a point and a construction axis an axis, otherwise the command says which one is not.
- 5112039928: Fixed: the search has no limit any more and finds the earliest step.
- 5112039936: Fixed: the construction point or axis counts as a change of what is measured.
- 5112039943: Fixed: Escape lets go of a pressed label and leaves Measure open.
- 5112039950: Added to the guide, with the reason the row shows.
- 5112039913, 5112039845: Moved into `cad-geom`, the numbers are the same.

## Prüfungen

Tests, gelaufen auf `d10542133a` (die Clippy-Zeile danach ändert das Verhalten nicht, die Engine-Tests liefen danach nicht noch einmal):

- Engine, Bibliothekstests: 465 zu Messungen und Markups, 607 zu Komponenten, Verknüpfungen, Verschieben und Eigenschaften, alle bestanden (die Filter überschneiden sich).
- Zwölf der 13 neuen Engine-Tests liefen vorher auf dem Stand ohne die Korrekturen: alle zwölf scheitern, jeder an der erwarteten Stelle.
- doc, Bibliothekstests zu Ausdrücken, Parametern, Messungen, Konfigurationen und neueren Dateien: 276 bestanden.
- ui-egui, Bibliothekstests zu Messungen, Beschriftungen und Schnitten: 269 bestanden, dazu 176 zu Escape und Eigenschaften.
- `cad-geom`: 17 Tests zu Masse und Maßzeichen bestanden.
- Ohne die Korrektur nicht gelaufen: der doc-Test zu 5112039884, die Zeilen zu 5112039857 und der UI-Test zu 5112039943.

Auf dem Kopf `603961e4af`:

- Clippy `--all-targets -D warnings` für doc, engine und ui-egui ohne Meldung, für `cad-geom` ebenso.
- wasm32: `cargo check` für doc, io, exchange, engine, ui-egui und web.
- exchange `--test edits`: 9 bestanden
- xtask `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `maths-copies`, `raw-files`, `assets`, `ui-text-ids`; `cargo fmt --check` (vor der Clippy-Zeile, diese ist einzeln geprüft).

Jeder der vier Engine-Commits baut für sich (`cargo check -p solidcraft-engine`). Nicht gelaufen: die vollständigen Testreihen.

Die Zeile `Claude-Session` steht in den Commits, weil meine Umgebung sie verlangt. Beim Übernehmen kann sie weg.
