# Bericht zu 44967: drei Bot-Hinweise

Commit: `d02f096e30e72fec15d66739bf6663ff3c4579b5`, direkt auf `3ea79803d0c39ef0539bec0891953b0fef63e6eb`, nur auf dem Sitzungszweig `claude/charming-heisenberg-6ulbua`. Kein Merge von main, nichts auf GitHub geschrieben. Autor und Committer: `6246609+maxwxyz@users.noreply.github.com`.

Alle drei Hinweise treffen zu.

| Hinweis | Antwort auf Englisch |
|---|---|
| 5101023899 | Fixed: views are now grouped by what changes the model itself, the configuration row and the step of a motion study that sets configurations or parameters, so such a view is no longer compared with one of the design as it is; exploded views and studies that only move parts still are (`a_view_whose_study_sets_a_configuration_is_not_advised_of_with_the_design`). |
| 5101023892 | Fixed: when the values differ, the fix names only the frame without effect for deleting, and "one of the two" is left for equal values (`a_frame_that_another_one_makes_useless_is_advised`). |
| 5101023876 | Fixed: filters are compared by the rule behind `ModelFrame::matches_filters`, now `annotations::same_filters`, so 800 µm and 0.8 mm count as one cutoff, with owners and parameter order kept (three new rows in `a_frame_that_another_one_makes_useless_is_advised`). |

## Gelaufen

- 657 Engine-Tests (PMI und Annotationen, Zeichnungsprüfung, Zeichnungsansichten, Schemas): 656 bestanden. Der eine Fehlschlag, `a_zh_cn_drawings_section_label_and_title_block_print_in_chinese`, braucht eine chinesische Schrift, die in diesem Container fehlt, und hat mit der Änderung nichts zu tun.
- Clippy für die Engine mit Tests und ohne: keine Meldung (beim Lauf mit Tests waren die Prüfungen auf unbenutzten Code aus, weil nicht passende Tests örtlich weggelassen waren).
- rustfmt auf den geänderten Dateien, dazu `cargo xtask lists`, `layers`, `mesh-decisions`, `app-geometry`, `maths-copies` und `assets`: ohne Befund.
- Probe-Merge mit main (`493ef0ff57`): dieselben zwei Konflikte wie bei `3ea79803d0`, in `annotation_check.rs` und `cmd/mod.rs`, beide Seiten behalten.

## Nicht gelaufen

Volle Testsuiten, Fenster, wasm.

## Nebenwirkung

`Choice::configuration()` hatte nur diesen einen Aufrufer und ist durch `Choice::model_state()` ersetzt.

Der Zweig für später, `f673d8fd74` (überflüssiges ±, Text `36558-3.md`), liegt noch auf `3ea79803d0` und braucht diesen Commit, sobald er im PR ist.
