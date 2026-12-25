# Pakete für die Umsetzung

Ein Paket ist eine Cloud-Sitzung mit eigenem Branch und einem PR. Innerhalb einer Stufe hat keine Datei zwei Besitzer. Das habe ich mit einem Skript über die Dateilisten unten geprüft. Eine Stufe beginnt, wenn die vorige gemergt ist, sonst kommen Konflikte.

| Stufe | Paket | Branch | Issue | wartet auf |
|---|---|---|---|---|
| 1 | A Eingabe und gemeinsamer Helfer | `claude/signs-1-input` | 02 | nichts |
| 1 | E Kataloge und Katalogprüfung | `claude/signs-1-catalogs` | 04 | nichts |
| 2 | B Felder im UI-Kit | `claude/signs-2-fields` | 01 | A |
| 2 | C Anzeigen im Fenster | `claude/signs-2-readouts` | 01 | A |
| 2 | D Zeichnung und Skizzentoleranz | `claude/signs-2-drawings` | 03 | A, für den Zeichnungsteil Entscheidung zu #15539 |
| 2 | F Meldungen der tieferen Crates | `claude/signs-2-messages` | 04 | A |
| 2 | G Infozeichen im Zeichnungsbedienfeld | `claude/signs-2-info-icon` | 05 | A (gleiche Datei) |
| 3 | W Meldungen am Fenster und Wächter | `claude/signs-3-guard` | 01 | B, C, D, G |
| 4 | H Übrige Zeichen im Fenster | `claude/signs-4-window-signs` | 04 | W |
| offen | J `°` in Formelfeldern | `claude/signs-5-degree-fields` | noch keins | H und Entscheidung |

Wer wenig parallel fahren will: A, B, C, W sind der Kern und ergeben zusammen Issue 01 und 02. D, E, F, G sind davon unabhängig verschiebbar, solange die Stufen eingehalten werden.

Für alle Pakete gilt: Claim als Entwurfs-PR, vorher offene PRs prüfen. Vor dem Push `cargo xtask ci`. Regressionstests in die vorhandenen Testdateien neben der geänderten Datei, keine Datei je Fehler. Bilder vorher und nachher bei allem Sichtbaren. Testdateien gehören dem Paket, dem die geprüfte Datei gehört.

## Stufe 1

### A Eingabe und gemeinsamer Helfer

Aufgabe:

1. `crates/display-units` bekommt `Signed`, `typed` und `shown` mit Tests. Keine neue Abhängigkeit in dieser Crate.
2. Die Abhängigkeit in den Manifesten aller Crates eintragen, die sie später brauchen, damit Stufe 2 `Cargo.lock` nicht anfasst.
3. Alle Stellen aus Bericht 3.1 über `typed` führen, dazu Exponent und `﹣` im Formelleser, `–` nach der Regel aus 3.4.
4. Getipptes und Eingefügtes in den Wertfeldern des UI-Kits sofort zu `-` falten. Gemalt wird noch nichts anders. `cell_editor_frame` dient auch für Namen und Kommentare, deshalb sagen die Aufrufer künftig, ob die Zelle einen Wert enthält.

Dateien:

- `Cargo.lock`
- `apps/solidcraft-cli/`: `Cargo.toml`
- `apps/solidcraft-cli/src/`: `lib.rs`, `preview.rs`, `render.rs`
- `crates/display-units/`: `README.md`
- `crates/display-units/src/`: `lib.rs`
- `crates/doc/`: `Cargo.toml`
- `crates/doc/src/`: `assembly.rs`, `config_rules.rs`, `document.rs`, `expr.rs`, `hole_reference.rs`, `params.rs`, `project.rs`, `project3d.rs`, `weld_import.rs`
- `crates/engine/`: `Cargo.toml`
- `crates/engine/src/`: `generator/csv_table.rs`
- `crates/io/`: `Cargo.toml`
- `crates/io/src/`: `airfoil.rs`, `point_cloud.rs`
- `crates/script/`: `Cargo.toml`
- `crates/script/src/`: `maths.rs`
- `crates/sketch/`: `Cargo.toml`
- `crates/ui-egui/`: `Cargo.toml`
- `crates/ui-egui/src/`: `configurations_ui.rs`, `dialogs_assembly.rs`, `dim_view.rs`, `dim_view/window.rs`, `drawing_workspace/detail.rs`, `drawing_workspace/panels.rs`, `drawing_workspace/placement.rs`, `end_plate_canvas.rs`, `feature_dims.rs`, `params_dialog.rs`, `params_named.rs`, `plugin_menu.rs`, `tool_form/sketch_controls.rs`
- `crates/ui-kit/`: `Cargo.toml`
- `crates/ui-kit/src/`: `fields.rs`, `grid.rs`, `value_focus.rs`

Tests:

- `display-units`: `Signed` mit 0, −0.0, −0.004 bei zwei Stellen, `inf`, Breite und Genauigkeit. `shown` mit `(-5, 3)`, `[-90, 90]`, `10-20`, `1/4-20`, `M8x1`, `B-B`, `ISO 7380-1`, `"STRIP-5"`, `2026-12-25`, `1e-5`, `box/-x`, Umkehrprobe `typed(shown(t)) == t`.
- `doc/expr.rs`: `1e−3 mm`, `1e−3` mit einem Parameter `e`, `–5 mm`, `10–20 mm` abgelehnt, `'a–b'` unverändert, Fuzz-Test des Lexers weiter grün.
- `ui-kit`: Einfügen von `−5 mm` in jedes Wertfeld, danach Pfeiltaste, Rad, Ziehen an der Beschriftung. Namen und Kommentare bleiben unverändert.
- Je eine Prüfung für Ansichtswinkel, Versatz, Detailmitte, Plugin-Ganzzahl, CSV der Schweißpunkte.
- `hostile_params_never_panic` läuft unverändert mit.

Achtung: `config_rules.rs:436` und die Stellen für gespeicherte Koordinaten ändern, wie eine vorhandene Datei mit `−` gelesen wird. Das ist eine Korrektur, im PR nennen.

### E Kataloge und Katalogprüfung

Aufgabe: `...` zu `…`, Minus in den drei Texten und ihren Übersetzungen, Bereiche mit `–`, `±` in `vi`, `g/cm³` in `zh-TW`, `×` in `es`, Zoll in `ui.end_plate.snap_*`. Nur Werte ändern, keine Schlüssel. Danach Prüfung in `cargo xtask lists`.

Dateien:

- `assets/locales/*.json`, `assets/locales/pending/*.json`, `xtask/src/lists.rs`

Tests: Die Prüfung selbst mit guten und schlechten Beispielen (`ISO 7380-1`, `1/4-20`, `M5x0.5` müssen durchgehen). `cargo xtask lists`. Tests im Fenster, die einen Text mit `...` suchen, anpassen.

Hinweis: In `pending/` arbeiten andere PRs gleichzeitig. Kurz halten, schnell mergen.

## Stufe 2

### B Felder im UI-Kit

Aufgabe: Wertfelder malen `shown(text)` über `TextEdit::layouter`, der Text bleibt. Zahlenfelder über den Formatierer in `value_focus.rs`. `copy_cell` kopiert mit `-`. Die Anzeigen in den Dateien dieses Pakets gleich mit umstellen, damit C sie nicht anfasst.

Dateien:

- `crates/ui-egui/src/`: `canvas.rs`, `configurations_ui.rs`, `dim_view.rs`, `dim_view/window.rs`, `end_plate_canvas.rs`, `feature_dims.rs`, `params_dialog.rs`, `params_named.rs`, `sketch_dims.rs`, `tool_form/sketch_controls.rs`
- `crates/ui-kit/src/`: `fields.rs`, `grid.rs`, `intent/values.rs`, `layout.rs`, `number_pad.rs`, `plugin_ui/mod.rs`, `value_focus.rs`

Tests: `−5 mm` gemalt, Text `-5 mm`. Tippen, Cursor, Auswahl, Einfügen, Rückgängig gegen ein Feld ohne Umwandlung verglichen. Fokus rein und raus ohne Änderung, ohne Rückgängig-Schritt. Kopieren ergibt `-`. Name und Kommentar werden nicht verändert. Rechts-nach-links-Oberfläche einmal ansehen.

### C Anzeigen im Fenster

Aufgabe: Anzeigen aus Bericht 2.3 bis 2.10 (Art „Anzeige“) auf `Signed` umstellen, dazu die Felder mit eigenem Formatierer (`breaks.rs`, `loft_handles.rs`). `quick_measure.rs:414` kopiert mit `-`. Keine Funktion ändern, die Feldtext liefert.

Dateien:

- `crates/ui-egui/src/`: `agent_chat/summary.rs`, `browser/range_track.rs`, `design_properties.rs`, `dialogs.rs`, `dialogs_assembly.rs`, `dialogs_capture.rs`, `dialogs_coupling.rs`, `dialogs_dense.rs`, `dialogs_frame.rs`, `dialogs_generator.rs`, `dialogs_midsurface.rs`, `dialogs_shaft_spline.rs`, `dialogs_surface.rs`, `dialogs_weld.rs`, `drawing_sheet_page/view_tools.rs`, `drawing_workspace/breaks.rs`, `forms_prototype/controls.rs`, `forms_prototype/diagnostics.rs`, `forms_prototype/transform_feedback.rs`, `joint_handles.rs`, `loft_handles.rs`, `material_card_review.rs`, `panel_runtime/plugin.rs`, `place_gizmo/frame_anchor.rs`, `place_gizmo/look.rs`, `prefs.rs`, `prefs/pen.rs`, `quick_measure.rs`, `render_ui/scene.rs`, `render_workspace_cpu.rs`, `render_workspace_environment.rs`, `render_workspace_hdr.rs`, `sketch3d.rs`, `sketch_cursor_readout.rs`, `sketch_text_handles.rs`, `sketch_tools.rs`, `snap_wake.rs`, `surface_types_view.rs`, `timeline.rs`, `timeline_2d/assembly.rs`, `tool_form/motion_controls.rs`, `view_angles.rs`, `viewport.rs`, `viewport_details.rs`, `viewport_status.rs`

Tests: In den Testdateien daneben je Gruppe ein Fall mit negativem Wert und einer mit −0.001. `drawing_sheet_page_tests.rs` und `viewport_overlays_tests.rs` enthalten heute gemalte Texte mit `-`.

Im PR sagen: Die Werte in Dateien, JSON und Zwischenablage sind gleich geblieben.

### D Zeichnung und Skizzentoleranz

Aufgabe: Sonderfall in `rounded_as_asked` entfernen, `length_format.rs`, `suffix` in `tolerance.rs`, `±` statt `+-` in `model.rs`. Der Teil Skizze kann ohne Entscheidung gehen. Fällt die Entscheidung zu #15539 dagegen aus, bleibt nur dieser Teil.

Dateien:

- `crates/doc/src/`: `drawing/dimension.rs`, `drawing/dimension_tests.rs`, `drawing/length_format.rs`
- `crates/engine/src/`: `cmd/drawing_dimension_tests.rs`, `cmd/sketch_import.rs`, `drawing_dimension_paper_tests.rs`
- `crates/sketch/src/`: `model.rs`, `tests.rs`, `tolerance.rs`

Tests: Koordinatenmaß in allen Profilen, in mm, Zoll und Brüchen. PDF-Text auf U+2212 prüfen. Die vorhandenen Erwartungen mit `-` ändern und im PR begründen (`solidcraft-kernel-rules` verlangt das für Erwartungswerte).

### F Meldungen der tieferen Crates

Aufgabe: `°`, `×`, `±`, `≤`, `mm²`, `…` in Sätzen, die im Code stehen (Bericht 5.1 bis 5.5). Das Minus vor Zahlen bleibt, das macht W am Fenster. `-0` in `sheet_hardware.rs` beheben, Debug-Text in `surface.rs:1054` gleich mit.

Dateien:

- `crates/craft-plugin/src/`: `screen.rs`
- `crates/doc/src/`: `config_styles.rs`, `document.rs`, `drawing/hardware_callout.rs`, `drawing/hole_callout.rs`, `eval_edit_face.rs`, `eval_more.rs`, `expr.rs`, `frame_cope.rs`, `parting_draft.rs`, `physical_material.rs`, `render_job.rs`, `render_resources.rs`, `sheet_hardware.rs`
- `crates/engine-cam/src/`: `lib.rs`
- `crates/engine/src/`: `cmd/canvas_sketch.rs`, `cmd/compare_picture.rs`, `cmd/contact_sweep.rs`, `cmd/drawing_note.rs`, `cmd/edit.rs`, `cmd/generator.rs`, `cmd/joints.rs`, `cmd/limit_warnings.rs`, `cmd/motion_limits.rs`, `cmd/motion_simulate_inputs.rs`, `cmd/render/environment.rs`, `cmd/surface.rs`, `cmd/tolerance_stack.rs`, `plugin.rs`, `plugin/package.rs`, `title_block_text.rs`
- `crates/feature-cam/src/`: `lib.rs`
- `crates/feature-cell-grid/src/`: `sketch.rs`
- `crates/feature-mesh-fit/src/`: `untessellator/validate.rs`
- `crates/feature-weld/src/`: `weld.rs`
- `crates/geom/src/`: `drawing_sheet.rs`
- `crates/gpu/src/`: `path/mod.rs`
- `crates/io/src/`: `catalog/entry.rs`, `excellon.rs`, `gerber.rs`, `gerber_set.rs`
- `crates/kernel-api/src/`: `sweep.rs`
- `crates/kernel-solidcore/src/`: `sweep_path.rs`
- `crates/render/src/`: `job/aging.rs`, `job/cpu_sky.rs`, `job/volume.rs`, `lighting/environment.rs`, `mapping.rs`
- `crates/window-gpu/src/`: `painter.rs`

Tests: Vorhandene Erwartungen anpassen. Vorher prüfen, wer Meldungen liest: `crates/mcp/src/mesh_warnings.rs`, `Locale::diagnostic` mit seinen Mustern und `doc/eval.rs:20265`. Ein geänderter Satz, der in einem Katalog als Schlüssel steht, verliert sonst seine Übersetzung.

### G Infozeichen im Zeichnungsbedienfeld

Aufgabe: `ⓘ` durch das Symbol aus dem UI-Kit ersetzen oder weglassen. In derselben Datei die drei Minuszeichen (Zeilen 739, 1022, 1038) auf `Signed` umstellen.

Dateien:

- `crates/ui-egui/src/`: `drawing_workspace/panels.rs`

Tests: Alle Zeichen dieser Texte und des englischen Katalogs sind in der Schriftkette, mit `⌥` als benannter Ausnahme. Bild aus der Webfassung.

## Stufe 3

### W Meldungen am Fenster und Wächter

Aufgabe: `shown` auf das Ergebnis von `diagnostic` und `friendly_error`, dazu die drei Stellen, die daran vorbeigehen. Danach den Wächter im Testgerüst einschalten und beheben, was er findet.

Dateien:

- `crates/ui-egui/src/`: `dialogs_all_tests.rs`, `expression_complete.rs`, `i18n.rs`, `lib.rs`, `scenario.rs`
- `crates/ui-kit/src/`: `type_face.rs`

- dazu einzelne Stellen, die der Wächter findet

Tests: Szenario mit einem Modell links unter dem Ursprung, das Messen, Eigenschaften, Parameter und die Dialoge öffnet. Der Wächter selbst mit einem absichtlich falschen Text. Laufzeit der Oberflächentests vorher und nachher messen, der Wächter läuft bei jedem Bild.

`dialogs_midsurface.rs` und `dialogs_generator.rs` stehen in C, damit W nur noch den Wächter und die Meldungen trägt.

## Stufe 4

### H Übrige Zeichen im Fenster

Aufgabe: Bericht 5.1 (nur Anzeigen), 5.2, 5.4, 5.5 in `crates/ui-egui/src`: `params_dialog.rs`, `timeline_2d/assembly.rs`, `dialogs_coupling.rs`, `tool_form/motion_controls.rs`, `dialogs_assembly.rs`, `loft_handles.rs`, `dialogs_sheet.rs`, `home.rs`, `agent_cursor.rs`, `browser.rs`, `dialogs_library.rs`, `dialogs_weld.rs`, `render_ui/appearance.rs`, `material_card_review.rs`, `brush_3d.rs`, `surface_types_view.rs`, `forms_prototype/diagnostics.rs`.

Allein in seiner Stufe, weil es fast nur Dateien aus B und C berührt.

Tests: neben den Dateien. Der Wächter kann um `...` und ` deg` erweitert werden, wenn Feldtext ausgenommen ist.

### J `°` in Formelfeldern (nur nach Entscheidung)

`dialogs.rs:10442`, `dialogs_move.rs:1479`, `dialogs_assembly.rs`, `canvas.rs`, `sketch_transform_ui.rs`, `sketch_modify_ui.rs`, `sketch_move_ui.rs`, `dialogs_helix.rs`, `dialogs_constrain.rs`, `dialogs_thread.rs`, `dialogs_shaft_spline.rs`, `loft_handles.rs`, `place_gizmo/`, `sketch_dims.rs`, `ui-kit/number_pad.rs`. Der Text wird gespeichert. Ausgabe 0.11.1 liest `°`, für ältere habe ich keinen Beleg. Sehr viele Tests erwarten `deg`.

## Nicht als Paket vorgesehen

- 3D-Text und Teilenummern aus Parametern (Bericht 4.3).
- Nebenbefunde aus Bericht 9: eigene kleine Issues, wenn gewünscht. `quick_measure.rs:286, 292` liegt in C und ließe sich dort nicht mit erledigen, weil es ein anderes Thema ist.
