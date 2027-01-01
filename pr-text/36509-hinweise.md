# 45839 (#36509): die elf Bot-Hinweise

## Bericht

- **Stand:** `fbf22d579e41efd6be3dd373cd4931578d001665`, zwei Commits auf `1c845985d5a0dcb4dc1ae74ab253442052829f58`, erreichbar über diesen Sitzungszweig. Nichts auf den PR-Zweig gepusht, `main` nicht gemergt.
  1. `0b5725b4db0720092aedafa0c8fc3e174dbe31aa` Scan Deviation: what the scan does not face is not scanned
  1. `fbf22d579e41efd6be3dd373cd4931578d001665` Scan Deviation: whole triangles without a distance, and the window's loose ends
- **Alle elf Hinweise waren berechtigt und sind behoben.** Zehn sind Fehler im Programm, 5115230779 betrifft nur einen Test.
- **Bilder:** Die App wurde neu gebaut und der Ablauf der PR-Bilder wiederholt. Alle 13 Aufnahmen sind pixelgleich zu den alten, im PR muss kein Bild ersetzt werden. Auch die Zahlen des echten Scans sind gleich (3.111 von 12.673 Punkten in ±0,1 mm, 4.399 von 5.664 mm² nicht gescannt).
- **Verbleibende Grenze:** Liegt ein Scan tiefer als die halbe Wandstärke im Material, ist er der anderen Seite näher und wird in beiden Richtungen als Scan dieser Seite gelesen. Aus den Abständen allein ist das nicht zu erkennen, und der Umlaufsinn eines Scan-Netzes ist nicht verlässlich. Das steht jetzt in `docs/point-clouds.md`.
- **Gelaufen** (Linux, Profil `ci`):
  - Engine, betroffene Filter: 1.629 bestanden, 2 ignoriert, 1 rot. Rot ist weiter nur `a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` (Schriftauswahl dieses Rechners, siehe `issue-zh-cn-note-test-fonts.md`).
  - Oberfläche, betroffene Filter: 1.608 bestanden, 7 ignoriert. Darin alle 12 Tests des Fensters.
  - `cad-geom` 1.349 bestanden, 1 ignoriert. `solidcraft-viewport` 135 und `solidcraft-viewport-gpu` 212 bestanden, zusammen 5 ignoriert. `solidcraft-gpu` `analysis_hooks` 8 bestanden.
  - Clippy `--all-targets -D warnings` für `cad-geom`, Engine, Oberfläche, Viewport, Viewport-GPU und GPU: sauber. `cargo fmt --check` und `cargo check` von `solidcraft-web` für wasm32: sauber.
  - xtask `layers`, `mesh-decisions`, `ui-containers`, `lists`, `icons`, `licences --check`, `i18n --no-registry`, `app-geometry --base`: sauber. Der frühere Hinweis, `app-geometry` ende mit Fehler, gilt mit `--base` nicht: Es meldet nur Altbestand und endet mit 0.
- **Gegenlauf:** ein Bau, in dem sich jede Korrektur einzeln abschalten ließ. Abgeschaltet schlägt jeweils genau der Test aus der Tabelle fehl, mit allen Korrekturen bestehen alle.
- **Genauigkeit der Angabe:** Nach den großen Läufen von Engine und Oberfläche änderten sich für Clippy nur noch zwei Teststellen (`across.rs`, Haltefunktion in `scan_deviation_tests.rs`). Beide Testgruppen liefen danach noch einmal, die 12 Fenstertests im Bau des Gegenlaufs.
- **Nicht gelaufen:** `cargo xtask ci` als Ganzes, der lange Lauf von `cargo xtask i18n`, die übrigen GPU-Tests, Windows und macOS.

| Hinweis | Stelle | Test, der ohne die Korrektur fehlschlägt |
|---|---|---|
| 5115230759 | `solidcore/crates/cad-geom/src/across.rs`, `cmd/scan_deviation.rs` | `the_far_side_of_a_thin_plate_is_not_scanned`, `a_face_behind_another_one_is_not_scanned` |
| 5115230761 | `cmd/scan_deviation.rs` | `a_stop_and_the_result_exclude_one_another` |
| 5115230764 | `occurrences.rs`, `cmd/browser.rs` | `see_through_is_the_users_while_a_map_is_on` |
| 5115230769 | `plugin.rs`, `cmd/scan_deviation.rs` | `plugin_scan_deviation_brings_its_measurement` |
| 5115230771 | `view.rs` | `a_picture_fits_the_colours_to_what_it_shows` |
| 5115230775 | `ui-egui/src/scan_deviation.rs`, `dialogs.rs` | `a_selection_fills_the_box_of_its_kind` |
| 5115230779 | `ui-egui/src/scan_deviation_tests.rs` | der Test selbst, `escape_stops_the_measuring` |
| 5115230783 | `ui-egui/src/scan_deviation.rs` | `a_refused_measuring_ends_as_failed` |
| 5115230788 | `ui-egui/src/scan_deviation.rs`, `viewport.rs` | `a_motion_study_step_of_other_bodies_has_no_map` |
| 5115230791 | `ui-egui/src/viewport.rs` | `every_move_over_a_map_draws_a_frame` |
| 5115230796 | `viewport/src/analysis.rs`, `viewport-gpu/src/capture.rs`, `ui-egui/src/viewport.rs` | `a_deviation_has_a_neutral_band_and_even_steps` (GPU) |

## Replies

- **5115230759:** Fixed in 0b5725b4db: a point of the body now counts as scanned only if the scan's nearest point lies straight off its face, on the same side as the way back, and with no other face between, so neither the bottom nor the walls of your 0.4 mm plate count, nor does a slot floor under a lid, while the top still reports its full 5 mm.
- **5115230761:** Fixed in 0b5725b4db: stopping and keeping the result now exclude one another, so a stop that arrives before the map is kept discards it and is recorded as stopped, and a later one reports that it is too late.
- **5115230764:** Fixed in 0b5725b4db: See Through now looks at the opacity the user set, without the analysis, and the choice stays when the map is turned off.
- **5115230769:** Fixed in 0b5725b4db: a plugin run now hands over the measured map with its request; only that one map is added, and it goes through the same limited store as a direct call.
- **5115230771:** Fixed in 0b5725b4db: the scene takes its color end again once the scan's map is there, so the first picture after a move uses the same scale as the second.
- **5115230775:** Fixed in fbf22d579e: a selection made before the command is sorted by kind, a mesh body into the scan box and a CAD body or its faces into the other one, with faces kept as faces.
- **5115230779:** Fixed in fbf22d579e: the test now holds the worker until Esc has been pressed, so it no longer depends on the size of the scan.
- **5115230783:** Fixed in fbf22d579e: a refused measuring now ends as failed, with its reason, in the list of operations.
- **5115230788:** Fixed in fbf22d579e: while a Motion Study step shows other bodies, the scan has no colors, no key lengths and nothing to read under the pointer; closing the study brings the same measurement back.
- **5115230791:** Fixed in fbf22d579e: with a map on, every pointer move draws a frame.
- **5115230796:** Fixed in fbf22d579e: both upload paths now use one rule that gives all three corners of a triangle the same mark, failed before left out, so the marks are never blended.

## Geänderte Zeilen für den PR-Text

Im Abschnitt Change ersetzt dies den letzten Punkt von „How it behaves in less obvious cases“:

> - The way back uses about 20,000 points spread evenly over the faces. A point counts as scanned only if the scan's nearest point lies straight off its face, on the same side, with no other face of the body between. The far side and the walls of a thin plate are therefore reported as not scanned, however close they are. The tolerance has no say in it, so a wide one cannot turn a gap into agreement.
> - A scan that lies deeper in a wall than half its thickness is nearer to the wall's other side and is read as a scan of that side, in both directions.

Dazu als neue Punkte derselben Liste:

> - What is selected before the command goes to the box that takes it: a mesh body is the scan, a CAD body or its faces are what it is measured to.
> - While a Motion Study step shows another configuration, the scan has no colors, because the bodies on screen were not measured.

Im Abschnitt Validation ersetzt dies die Commit-Angabe und die Testzahlen:

> Expected values are worked out by hand in the tests, not taken from a run. Run on `fbf22d579e41efd6be3dd373cd4931578d001665`, Linux x86-64, `ci` profile:
>
> - `cargo test -p solidcraft-engine --lib`, the tests of deviation, surface analysis, status items, schemas, command state, browser, point clouds, body comparison, plugins, ribbon, occurrences and views: 1,629 passed, 2 ignored, 1 failed (`a_zh_cn_drawings_section_label_and_title_block_print_in_chinese`, as before).
> - `cargo test -p solidcraft-ui-egui --lib`, the tests of this window, the viewport, toolbar, dialogs, opacity, operations and motion studies: 1,608 passed, 7 ignored.
> - `cad-geom` 1,349 passed, 1 ignored; `solidcraft-viewport` and `solidcraft-viewport-gpu` 135 and 212 passed, 5 ignored; `solidcraft-gpu`, `analysis_hooks`, with a software Vulkan driver: 8 passed.
> - A plate 0.4 mm thick with a scan 5 mm above its top: 200 of 424 mm² scanned, all of it the top, at 5 mm. The bottom and the walls are not scanned.
> - Each fix of the review was switched off once: its test fails without it.
> - `cargo clippy --all-targets -- -D warnings` for every crate changed since `1c845985d5`, `cargo check` of `solidcraft-web` for wasm32, `cargo fmt --check` and `cargo xtask layers`, `mesh-decisions`, `ui-containers`, `lists`, `icons`, `licences --check`, `i18n --no-registry` and `app-geometry --base`: clean.

Die Zeilen zu `solidcraft-geom` und `xtask` im bisherigen Text stammen vom Stand `1c845985d5` und müssen so gekennzeichnet bleiben. Der Halbsatz, `app-geometry` ende mit einem Fehler, kann entfallen.
