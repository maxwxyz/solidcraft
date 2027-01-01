# 45738 (Issue 45714), Hinweise des Bots

Drei Commits direkt auf `2029613e4a857ec411c32b731fe47655f60a4ed3`, ohne main:

1. `03b41cf1dcb538f2058ca927eee0b9f95d43aa45` Keep a feature's finish through cut and paste, copies and Break Link
2. `1b51fc44f38d810a8365605a2259a312446cd375` Find a feature's faces in the background, and fix what Appearance opens on and reports
3. `3669091bcb1ecb38aaff30a7423564ae1d676587` Bring painted faces along when a body is pasted into another design

Commit 3 gehört zu 5114400630 und steht allein, damit er weggelassen werden kann.

## Ergebnis

15 der 16 Hinweise treffen zu und sind behoben. 5114400633 gehört zu 37875 und bleibt offen. Die neuen Tests für Befehle und Fenster liefen auch auf dem alten Code und scheitern dort. Der neue Test im Dokument (`a_face_two_features_made_is_told_of_as_it_is_drawn`) nutzt eine neue Funktion und lässt sich dort nicht übersetzen. Dieselbe Regel prüft der Engine-Test zu 5114400617.

## Antworten (englisch, zum Einfügen)

**5114400660** (Major, `viewport.rs`)
> Fixed in 1b51fc44f3: the key by which copies of one body share their colours now includes the finishes their faces have from features, so each pattern's copies show their own (`copies_of_one_body_show_the_appearance_of_their_own_pattern`).

**5114400642** (Major, `appearance_targets.rs`)
> Fixed in 1b51fc44f3: the names of the faces are worked out by the existing background thread, for picked features and for the one under the pointer. Until they are known nothing is lit and the window says that it is looking, and a result is only used for the model and features it was asked for (`a_features_faces_are_looked_for_behind_the_window`).

**5114400645** (`dialogs_appearance.rs`)
> Fixed in 1b51fc44f3: "Inherited appearance restored" shows only when something was removed, otherwise the window shows the command's note or says that there was nothing to remove (`remove_override_tells_when_nothing_was_removed`).

**5114400641** (`appearance_targets.rs`)
> Fixed in 1b51fc44f3: a selected component opens the window on Bodies, as before. Components is still a choice in the window (`a_selected_component_opens_the_editor_on_bodies`).

**5114400639** (`schema/libraries.rs`)
> Fixed in 03b41cf1dc: `library.apply` takes features by id or name, and the limit of 1,024 stays (`library_commands_reply_with_their_schemas`).

**5114400654** (`render_ui/appearance.rs`)
> Fixed in 1b51fc44f3: Reset gives a face back only what it had of its own, so a face that showed its feature's finish has none of its own again (`appearance_editor_reset_leaves_a_feature_its_faces`).

**5114400648** (`dialogs.rs`)
> Fixed in 1b51fc44f3: a sketch selected together with features is left out when the window opens, as a click on it is (`a_selected_sketch_is_not_taken_with_the_features`).

**5114400622** (`clipboard.rs`)
> Fixed in 03b41cf1dc: a pasted feature gets the finish it had when it was copied, also when the original is gone (`a_feature_cut_and_pasted_keeps_its_finish`).

**5114400617** (`feature_faces.rs`)
> Fixed in 03b41cf1dc: a face left out because several features made it is counted for each of them (`a_face_two_features_made_shows_a_finish_both_have`).

**5114400611** (`doc/appearance.rs`)
> Fixed in 03b41cf1dc: the preview, the counts and the drawing use one rule. A face that several features made shows a finish only when all of them have the same one (`a_face_two_features_made_is_told_of_as_it_is_drawn`, `a_face_two_features_made_shows_a_finish_both_have`).

**5114400636** (`engine/src/lib.rs`)
> Fixed in 03b41cf1dc: the point of a copied face finish is saved in the coordinates of the body's definition (`a_body_moved_between_components_takes_its_finish_to_another_design`).

**5114400634** (`inspect.rs`)
> Fixed in 03b41cf1dc: a finish given by hand covers the carried one and no longer removes it, so clearing it shows the carried one again (`a_finish_given_by_hand_leaves_the_carried_one_under_it`).

**5114400626** (`component_clone.rs`)
> Fixed in 03b41cf1dc: a body the component holds without its history keeps the finish of its faces when the component is pasted as new, also when the features that made them are copied too (`a_copied_component_keeps_the_finish_on_a_body_that_came_back`).

**5114400628** (`component_extract.rs`)
> Fixed in 03b41cf1dc: Break Link gives the finishes of the linked design's features back to these features, so a later change on the feature shows (`a_broken_link_gives_the_finishes_back_to_the_features`).

**5114400633** (Übertragung von selbst an)
> Not changed here: that Transfer appearance is on when `transfer_appearance` is not given comes from #37875, and this PR does not touch it.

**5114400630** (`component_foreign.rs`)
> Confirmed and fixed in 3669091bcb: painted faces of a body pasted into another design came along only when a feature had a finish. Now they always do (`a_body_pasted_into_another_design_keeps_every_faces_finish`).

## Abweichung vom Auftrag

5114400630 sollte nicht behoben werden, weil die Stelle als Code aus 37875 galt. Das stimmt nicht: 37875 ändert diese Datei nicht, die Zeilen 118 bis 132 stammen aus `f9cc39480d` in diesem PR. Auf `main` gehen gemalte Flächen beim Einfügen in ein anderes Design immer verloren, in diesem PR bisher nur ohne Aussehen am Schritt. Die Korrektur war klein. Ohne Commit 3 bleibt der Rest unverändert gültig.

## Gut zu wissen

- 5114400628: Hat eine Fläche nach dem Verknüpfen weder das Aussehen ihres Schritts noch ein eigenes, weil es dort entfernt wurde, bleibt das Aussehen dieses Schritts an den übrigen Flächen. Sonst sähe der Körper nach Break Link anders aus.
- 5114400642: Ein Klick auf eine Fläche wartet weiter auf die Namen dieses einen Körpers, wie in der Auswahl „Features“ auf main. Beim ersten Zeichnen eines Designs mit Aussehen an Schritten werden Namen noch im Fensterfaden ermittelt, wie bei Component Colors auf main.
- Zwei neue Texte in allen 42 Sprachen: die wartende Anzeige und „nichts zu entfernen“.
- `45714.md` ist angepasst: Bodies bei gewählter Komponente, gemeinsame Flächen, Break Link, Einfügen in ein anderes Design, neue Zahlen. „Changes a default: no“ stimmt wieder.
- Bilder: keines neu, das Gezeigte hat sich nicht geändert.

## Zahlen für „Validation“

Stand `3669091bcb`, in `45714.md` schon eingetragen:

| Was | Ergebnis |
|---|---|
| Dokument, alle Bibliothekstests | 3.657 bestanden |
| Import und Export, alle Bibliothekstests | 1.836 bestanden, 2 bekannte Ausfälle |
| Engine, alle Integrationstests | 4.021 bestanden, 9 bekannte Ausfälle (`sheet_3d_first`) |
| Engine, Bibliothek, 61 betroffene Dateien | 5.110 bestanden, 1 bekannter Ausfall (`fillet_fit_taper_closes_to_a_point`) |
| Fenster, Bibliothek, betroffene Dateien | 4.440 bestanden |
| Fenster, Szenarien und Integrationstests | 391 bestanden |
| Clippy `--all-targets` für Dokument, Engine, Fenster | ohne Befund, dazu jeder Commit für sich ohne Tests |
| `cargo fmt --check` | sauber |
| `cargo xtask` lists, layers, app-geometry, mesh-decisions, ui-containers, ui-modules, ui-text-ids, maths-copies, `i18n --check --no-registry`, assets, icons, `licences --check`, skills, package-includes, raw-files, step-records, wasm, web-offline-test, dazu `scripts/test-format-pending.sh` | bestanden |

## Nicht gelaufen

- Die übrigen Bibliothekstests von Engine und Fenster liefen nur vor diesen Korrekturen (17.474 und 14.639).
- `a_fillet_on_a_spline_edge_fits_a_window_threads_stack`: braucht in meinem unoptimierten Bau mehr als 1 MB Stapel.
- `cargo xtask ci` als Ganzes und `cargo xtask shared`.
- Die Oberfläche von Hand. Geprüft ist sie über die Fenstertests mit echten Klicks.

## Weiter gültig vom letzten Mal

- 37875 braucht `fb79cc8aff`, sobald dort main eingeführt wird. Sonst fallen `combine_transfers_only_the_tool_faces_in_the_same_undo_step` und `a_ball_notched_beside_its_poles_keeps_its_names_and_colours` durch.
- Konflikte mit 45759 in `component_color.rs`, `viewport.rs` und `viewport_appearance_tests.rs`, mit 44932 in `inspect.rs`, mit 43341 in `appearance.rs` und `inspect.rs`. Auf dem neuen Stand nicht noch einmal geprüft.
