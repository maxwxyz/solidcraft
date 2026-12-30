# 44627: Bot-Hinweis 5098841102

Commit: **`6125ad35bae2b02e508fe117b0c73225131f1665`**, direkt auf `99a7cb810b56c1008d68e01c7ea86889a4950a2a`. Er liegt nur auf dem Sitzungszweig (Branch `claude/charming-heisenberg-6ulbua`), der PR-Zweig ist unverändert.

**Der Hinweis trifft zu.** Er ist behoben: Die Regeln lesen das heutige Modell, deshalb überspringt `drawing.check` jetzt die Rahmen einer gehaltenen Ansicht. Die Ansicht selbst steht weiter als `out_of_date` in der Liste. Nach dem Update werden ihre Rahmen wieder geprüft.

Satz für GitHub:

> Fixed: `drawing.check` now leaves the frames of a view that still shows the model as it was to the next update, and lists the view as out of date as before; `a_frame_on_a_held_view_is_judged_after_its_update` covers it with the hinge held at 0° and driven to 30°.

## Geprüft

- Der neue Test hält das Blatt bei 0°, stellt das Scharnier auf 30° und erwartet keine Meldung. Nach dem Update erwartet er `angle_mismatch`. Ohne den Fix scheitert er, weil `angle_mismatch` schon vor dem Update gemeldet wird.
- Engine-Tests zu `drawing_gdt`, `drawing_check`, `annotation` und den Schemas: 292 bestanden, keiner fehlgeschlagen.
- Clippy der Engine mit und ohne Tests: keine Meldung. Beim Lauf mit Tests waren die Prüfungen auf unbenutzten Code aus, weil nicht passende Tests örtlich weggelassen waren.
- `rustfmt` auf den geänderten Dateien.

## Nicht gelaufen

Die ganze Engine-Suite, Tests des Fensters, wasm, die übrigen Prüfungen aus `cargo xtask`.

`docs/drawing-gdt.md` hat dazu einen Satz bekommen.
