# Bericht zu PR 44271, vier Bot-Hinweise

Commit: `8acedd84f98470f803a5bd4a06cc7243c20c1287`, direkt auf `dcbd0443e170b491393b5a42f0618c47fca137fc`. Der Kopf von `claude/standards-new-parts-and-links` war beim Holen genau dieser Stand. Gepusht ist nur auf den Sitzungszweig `claude/lucid-hypatia-ufwrkb`.

| Hinweis | Ergebnis |
|---|---|
| 5094980289, drawing_workspace.rs | Berechtigt. Der Link öffnet jetzt zuerst die Ansicht des ersten Blatts (`sheet_views::open_in`), meldet einen Fehlschlag in der Statuszeile und startet erst dann Sheet Settings. Test: `the_paper_size_opens_on_the_first_sheet`, mit und ohne Blattreiter. |
| 5094980293, model_gdt.rs | Berechtigt. Liegt die Ebene des Anmerkungsmodus in einer anderen Komponente, wird sie geleert, und das Werkzeug bleibt bei der gewünschten Komponente. Test: `a_components_standard_field_opens_on_that_component`. |
| 5094980300, files.md | Berechtigt. "Remember the last hole's settings" steht jetzt als Ausnahme im Handbuch. |
| 5094980303, files.md | Berechtigt. Das Handbuch sagt jetzt, dass nur Komponenten verglichen werden, die die Ansichten zeigen, und dass eine Zeichnung ohne Ansicht mit allen verglichen wird. So rechnet `differs_from_model` schon. |

## Was lief, auf dem Endstand

- ui-egui: `standards_window` 13 bestanden, `model_gdt` 12, `drawing_workspace::tests::sheet` 6, keine Fehler.
- Clippy für `solidcraft-ui-egui` mit `--all-targets -D warnings`, rustfmt für die geänderten Dateien.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`.
- Gegenprobe gemacht: Ohne die beiden Korrekturen scheitern die zwei neuen Tests.

## Was nicht lief

- `cargo xtask ci` im Ganzen, wasm, macOS, Windows.

## Braucht 44608 denselben Inhalt?

Ja. 44608 baut auf 44271 auf und ändert dieselben Dateien. Der Commit ist dort als Merge `62a96ff666e747fe9c1c49ccaaf74c2e83b6833c` enthalten, also mit derselben SHA und ohne zweite Fassung.

## Berichtigung zum PR-Text

Die 9 Fehler in `sheet_3d_first` kommen nicht aus einem gemischten Bau. Alle neun stehen in `tests/KNOWN_FAILING_TESTS`. Der Satz in `pr-text/40774.md` ist berichtigt und müsste noch in die Beschreibung von 44271 übernommen werden.

## Nebenbei gefunden

`control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run` scheitert auch auf diesem Commit und kommt nicht von ihm. Issue-Text: `pr-text/issue-break-link-test.md`.
