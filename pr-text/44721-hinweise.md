# Die vier Hinweise zu 44721

Commit `519c8b794bcc437063109b253cb2cb4e4d2552cf`, direkt auf dem PR-Kopf `2dd0acab408a1b2c167392621ceb5fcdf0024b71`. Er liegt nur auf `claude/loving-archimedes-x62l8x` und wartet dort. Nicht auf den PR-Zweig gepusht, main nicht gemergt.

## Je Hinweis (englisch, als Antwort verwendbar)

- 5098798119 (move the recipe to `solidcore-ops`), not changed: The check asks SolidCraft's own sketch solver (`crates/sketch`) whether the sketch still holds at two trial values. solidcore does not know that solver, so `solidcore-ops` cannot call it. Nothing is computed from coordinates here, only a dimension's value between its old and new one.
- 5098798123 (session-only readers), fixed: A repair now also counts what reads the dimension and is not in the design yet: an uncaptured move, a joint value, and an open Edit Face. The name stays and the preview lists the reader. Test `a_repair_keeps_what_an_uncaptured_move_reads`.
- 5098798131 (preview in a finished sketch), fixed: Changing a dimension from the model view now draws the sketch that the chosen repair gives. Test `a_way_out_of_a_finished_sketchs_dimension_is_drawn`.
- 5098798140 (row changed together with Enter), fixed: The offer is checked again after the parameter rows, so a value typed in the same frame is no longer answered with the older repair. Test `a_way_out_is_not_made_for_a_row_that_changed_with_enter`.

## Was lief

- `solidcraft-ui-egui`, Tests zu den beiden Auswegen, Bemaßungen, Feld und Fenster: 516 bestanden, 0 fehlgeschlagen, 2 ignoriert. Die zwei neuen sind dabei. Gelaufen auf `61ac346847`, dem Stand vor der Testkorrektur unten; der Code der Oberfläche ist derselbe.
- `solidcraft-engine`, Tests der Parameterbefehle, ebenfalls auf `61ac346847`: 161 bestanden, 1 fehlgeschlagen, 1 ignoriert. Der eine war der neue Test: er las die Verschiebung aus der falschen Zelle der Matrix (`[0][3]` statt `[3][0]`) und brach an seiner ersten Prüfung ab.
- `rustfmt --check` der geänderten Dateien und `git diff --check`: sauber.

## Was noch fehlt

- **Der berichtigte Engine-Test `a_repair_keeps_what_an_uncaptured_move_reads` ist nicht noch einmal gelaufen.** Bis dahin ist die Korrektur zu 5098798123 nicht belegt.
- Clippy für `solidcraft-engine` und `solidcraft-ui-egui` sowie die xtask-Prüfungen auf diesem Commit.
- Nicht geprüft, ob die zwei neuen Fenstertests ohne die Korrektur scheitern.
- `solidcraft-doc` ist unverändert.
