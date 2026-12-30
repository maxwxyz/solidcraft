# 44506 (#41263): neun Bot-Hinweise

Commit `3de7128ca0807cd95f265f081efb224384055227`, direkt auf `021b5bbf12952df47962392eb1abfe11358a5529`. Alle neun Hinweise treffen nach Prüfung am Code zu und sind behoben.

**Noch nicht bereit zum Push:** Die Fenstertests sind nur übersetzt (mit Clippy), nicht gelaufen. Sieben der neun Hinweise hängen ganz oder teils an ihnen. Auf Bitte der Projektzentrale nicht mehr angefangen.

## Je Hinweis

- **5099291213, 5099291233:** The handles of Surface Revolve and Surface Extrude now read the profile with the feature's own choice about construction curves; test `construction_curves_count_for_the_handles_as_for_the_feature` (not run yet).
- **5099291221, 5099291256:** The remaining arithmetic moved to `cad-geom` (`StripTurn::arc`, `beside_arrow`, `octave`); tests `an_arc_runs_from_one_angle_to_the_other`, `a_line_beside_an_arrow_stands_square_to_it` and `an_octave_is_the_power_of_two_below` (passed).
- **5099291244:** The side of an offset curve is looked for with its distance, and closer to the curve where the face is too narrow for that; kernel test `the_way_an_offset_goes_is_found_on_a_narrow_face` (passed), window test `an_offset_on_a_narrow_face_has_its_arrow` (not run yet).
- **5099291261:** A turn that snaps past its limit ends at the limit; test `a_turn_ends_at_the_whole_turn_and_not_at_the_step_past_it` (not run yet).
- **5099291269:** The preview keeps `unretried` when a parameter changes after the feature, so the certified retry runs; the case is added to `a_fast_preview_refusal_with_faces_is_retried_certified_and_keeps_its_list` (not run yet).
- **5099291279:** Two fields with the same parameter take the pulled value together; test `both_angles_of_a_surface_revolve_follow_their_one_parameter` (not run yet).
- **5099291283:** A parameter that is used elsewhere too no longer has to build with its old value: the feature is made with the pulled number, then the parameter changes, then the feature gets the parameter's name; test `a_parameter_is_pulled_away_from_a_value_that_builds_nothing` (not run yet).

## Gelaufen, auf Linux

- `cargo test -p cad-geom --lib strip_frame`: 7 bestanden.
- `cargo test -p solidcraft-kernel-solidcore --lib`: `offset_curve` 20 bestanden, `ruled` 35, `surface_extend` 182, `revolve` 32.
- `cargo test -p solidcraft-doc --lib`: `offset` 55 bestanden, 1 übersprungen; `surface` 353, 5 übersprungen.
- Clippy mit `-D warnings`, alle Ziele: `cad-geom`, `solidcraft-kernel-solidcore`, `solidcraft-kernel`, `solidcraft-doc`, `solidcraft-ui-egui`: sauber.
- `cargo fmt`, `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `ui-containers`, `ui-text-ids`, `raw-files`, `licences --check`: sauber.

## Offen

1. `cargo test -p solidcraft-ui-egui --lib`, mindestens `surface_handles`, `offset_curve`, `param`, `preview`, `revolve`, `taper`, `canvas::tests`, `dialogs::`, `undo_`. Die neuen Tests sind noch nie gelaufen, Fehler in ihnen oder im Code sind möglich.
2. Besonders ansehen: `rotation_handle` in `canvas.rs` gehört allen Werkzeugen mit Drehgriff, das Einrasten an der Grenze ändert sich also auch dort. Und die neue Folge aus drei Befehlen bei OK muss weiter ein einziger Schritt von Undo sein.
3. Engine-Tests, volle Testsuite, Web, Windows, macOS: nicht gelaufen.
4. Danach `pr-text/41263.md` anpassen: Stand und Zahlen unter Validation, und im Abschnitt Rationale die neue Reihenfolge bei OK.
