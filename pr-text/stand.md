# Stand 40233

Geprüft wird `76cfa12b8b0ac7b254473de9c4718471ecc7f41d` (Fork, `claude/export-3d-curves`), nicht der neuere Kopf `f3759ed2fdc3cbe051903dfecec93c35ea2b592f`.

**Fertig geprüft, es fehlt nichts mehr aus dem Auftrag.** Kein Fehler, der am PR liegt. Am Code ist nichts geändert, eine Korrektur auf dem neuen Kopf ist nicht nötig.

Der neue Kopf `f3759ed2fd` ist nicht gebaut. Gelesen ist nur seine Merge-Stelle, die Tabelle in `docs/book/src/guide/files.md`: Sie enthält beide Seiten (die Zeile zu gepacktem STEP aus main, die Kurven bei STEP und IGES aus dem PR).

## Tests

| Crate | Filter | Ergebnis |
|---|---|---|
| Engine, `step_export_regressions` | alle | 12 bestanden |
| Engine, Bibliothek | `sketch_3d_frame`, `import_component`, `schema::`, `cmd::file`, `export`, `step`, `iges` | 1500 bestanden, 1 rot (siehe unten), 6 ausgelassen |
| Engine, `integration` | `unit::schema`, `export`, `step`, `iges`, `sketch_curves`, `file` | 1060 bestanden, darunter der neue Test in `tests/unit/schema/file_tests.rs` |
| `solidcraft-io` | `step`, `iges`, `export`, `curve`, `write` | 205 bestanden, 2 ausgelassen |
| `solidcraft-doc` | `export_curves`, `project`, `eval::` | 754 bestanden, 20 ausgelassen |
| `solidcraft-kernel-api` | alle | 49 bestanden |
| `solidcraft-kernel-solidcore` | `step_out`, `iges_out`, `export`, `step`, `iges` | 476 bestanden, 7 ausgelassen |
| `solidcraft-mcp` | alle | 334 bestanden |
| `solidcraft-ui-egui` | `file_picker`, `toolbar`, `context_menu`, `dialogs`, `tool_definitions`, `export` | 2379 bestanden, 4 ausgelassen |
| `cad-geom` | alle | 724 bestanden, 1 ausgelassen |
| `solidcore-record` | alle | 101 bestanden |
| `solidcore-step` | alle | 459 bestanden, 2 ausgelassen |

Der rote Test ist `cmd::browser::tests::a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`. Er liegt nicht am PR: `browser.rs` ist gegenüber main unverändert. Zwei Nachbartests halten die Importprüfung für den ganzen Prozess an. Alle drei zugleich im selben Prozess: 12 von 12 Läufen rot. Nacheinander: 0 von 6 rot. Die CI startet jeden Test in einem eigenen Prozess.

## Prüfungen, alle sauber

- Clippy mit `--all-targets -- -D warnings`: `kernel-api`, `kernel-solidcore`, `kernel`, `io`, `doc`, `engine`, `mcp`, `ui-egui`, dazu `cad-geom`, `solidcore-record`, `solidcore-step`.
- `cargo check --tests` mit dem Ersatzkern (`kernel-stub`, ohne solidcore), wie in der CI. Der PR ändert `kernel/src/stub/export.rs`.
- `cargo fmt --all --check` in beiden Workspaces.
- `cargo xtask`: `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `ui-text-ids`, `skills`, `assets`, `i18n --check`, in solidcore `layers`.
- Stellen, die abbrechen können (solidcore): keine neuen gegenüber der Basis `069d5361f8`.
- Merge-Stellen gelesen (`docs/mcp.md`, `cmd/file.rs`, `schema/file.rs`, `io/src/lib.rs`, `formats/iges.rs`, `dialogs_dense.rs`, `file_tests.rs`): beide Seiten sind vollständig enthalten.

## Nicht gelaufen

- `cargo xtask kernel-cases --coverage`: abgebrochen, baut alles im Release-Profil neu. Der PR legt keinen neuen Befehl an.
- Ganze Suite, `cargo xtask ci`, wasm-Bau, Durchlauf in der App.

## Nachtrag zu 40227, 40231 und 40766

Die Tests unter `crates/engine/tests/unit` gehören zum Testprogramm `integration`, nicht zum Bibliothekstest. In meinen Berichten zu diesen drei PRs liefen sie nicht. Betroffen ist vor allem der geänderte `tests/unit/schema/component_tests.rs` (40227, 40231). Er ist dort nur übersetzt und von Clippy geprüft.
