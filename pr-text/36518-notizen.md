# 36518 (Entwurf 44404): Stand und Notizen für die Übernahme

## Wo der Stand liegt

- Commit `2f8af2c9ba1a49d51bf4f1f515865b62dc524bfa`: vier WIP-Commits direkt auf dem Claim-Commit `ea8337f89a3ac4c471e3aa9aaaa2c4be39f7d8e6`. Erreichbar über `claude/dazzling-wozniak-1gsunk`, nicht auf dem PR-Zweig `claude/rib-from-model-edges`.
- Die Commit-Nachrichten sind WIP und sollten vor dem Übertragen ersetzt werden.

## Aufbau

- `FeatureKind::Rib` hat ein neues Feld `along: Option<RibAlong { curves: Vec<RibCurve { id, at: ObjectRef }>, plane: Option<PlaneRef> }>` (`crates/doc/src/document.rs`). Mit `along` ist `sketch` 0, und `curves` hält die Ids `e1`, `e2` und so weiter. Reine Skizzenkurven einer Skizze werden wie bisher gespeichert.
- `crates/doc/src/eval_rib_picks.rs`: findet die Kanten und 3D-Kurven wieder, bestimmt die Ebene (Bezugsebene, sonst Skizzenebene, sonst die einzige Ebene durch die Kurven) und legt sie exakt darauf. Eine einzelne Gerade ohne Bezugsebene gibt `RIB_NEEDS_PLANE`.
- `flatness` und `plane_holds` liegen in `solidcore/crates/cad-geom/src/path.rs`.
- Muster und Spiegelungen geben den schon gefundenen Lauf über `RibSeed.run` weiter (`eval_more.rs`).
- `model_cache.rs`: Eintrag `rib_edge_records`, damit ein von einer älteren Version gespeichertes Modell nicht übernommen wird.
- Formatänderung: `crates/doc/src/format/pending/rib-from-model-edges.rs`.
- `crates/engine/src/cmd/rib_curves.rs`: liest `curves` und `plane`. `keep_curve_ids` hält die Ids beim Bearbeiten stabil.
- `crates/ui-egui/src/dialogs_rib.rs`: Kanten im Feld Curves, Bezugsebene erscheint nur bei Bedarf, verlorene Kanten werden getrennt aufgeführt.
- Texte in `assets/locales/pending/rib-from-model-edges.json`, Anleitungen `docs/book/command-guides/solid.rib.md` und `solid.web.md`, Längenfelder in `tests/units/length_fields.txt`.

## Geprüft

- `cad-geom`, Tests zu `path`: 14 bestanden.
- Engine mit engem Filter: 82 bestanden, 3 fehlgeschlagen. Bei den dreien lag der Fehler im Test selbst und ist korrigiert, sie liefen danach **nicht** erneut: `a_wall_names_the_edge_it_lost`, `a_wall_on_an_edge_of_a_moved_component_stands_on_that_edge`, `a_wall_on_edges_takes_its_plane_from_them_or_asks_for_one`.
- Von Hand gerechnete Volumen stimmen: Wand 5 × 2 × 30 = 300 mm³, nach der Längenänderung auf 40 mm 400 mm³, mit Trennwand 900 und 1200 mm³. Rückgängig, Speichern und Öffnen, 3D-Kurve, Kopien und stabile Ids sind bestanden.
- `cargo check -p solidcraft-ui-egui` sauber.
- xtask `lists`, `layers`, `app-geometry`, `mesh-decisions`, `skills`, `ui-containers`, `licences` und `test-format-pending.sh` sauber.

## Noch zu tun

1. Die drei Engine-Tests und die übrigen Rib- und Web-Tests laufen lassen.
2. Tests von `crates/doc`.
3. Fenstertests in `dialogs_all_tests.rs`, noch nie übersetzt: `rib_and_web_take_model_edges_and_ask_one_line_for_its_plane` und `an_edited_rib_lists_the_edge_it_lost`.
4. Clippy mit `--all-targets -D warnings` für cad-geom, doc, engine und ui-egui.
5. Bilder nachher (1280 × 720 und kleines Fenster). Bilder vorher habe ich, sie liegen in `pr-text/36518/`.
6. `pr-text/36518.md` mit `Fixes #36518`.

## Hinweise

- Kurven aus mehreren Skizzen (`#36495`) werden hier absichtlich abgelehnt, ebenso fehlt die benannte Auswahl als Quelle.
- 44053, 44067 und 44357 fassen Rib und Web ebenfalls an. Die Auswahl-Logik liegt deshalb in eigenen Dateien.
- Eine erneute Durchsicht der Änderungen am 30.12. ergab keinen Fehler.
