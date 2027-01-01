# 45836: Antworten auf die Hinweise

Commit: `613d83c34469c1fcd98b7945dd166d90d9fdd2a4`, direkt auf `2351e6a5c6efa528edb8d3f3fa85cd3a63ff6acb`. Die zwei Entwürfe von `claude/fixtures-45836` sind darin enthalten.

## Reply to bherbruck

> Thank you, all three points are in, in one commit on top of your merge.
>
> 1. **Designs saved by a release.** `crates/engine/src/tests/repair_loose_faces_saved.rs` opens two designs saved by 0.79.0. Both are first shown as saved, and both opens say that the result came out differently. The box with the curved loose cap is shown with its lens, 4281.00 mm³ in 12 faces, and then rebuilt with 4000 mm³ in 6, and the repair says that it left a face out. The box whose void misses a face is not linked to a file, so SolidCraft keeps its 4600 mm³ body as saved and says "volume 4600.000 mm³ saved, 3400.000 mm³ rebuilt". Undo or Use Rebuilt Body shows the 3400 mm³ one. That is what every open does for a part built in the design, so I left it as it is.
> 2. **When a void can't be told.** The Repair step now warns "It could not be told whether a closed shell inside the part is a void. Check its volume." The reply lists the faces of each such shell in `maybe_voids`. Only that shell stays a solid, the others are still placed, and a stop is still a stop. A shell is only asked about when its box lies in the box of another closed shell, so something else that can't be measured no longer matters.
> 3. **A solid made a void.** The result is as before, and the Repair step now says "1 solid inside the part was made a void. Its faces pointed outwards." It is said only for a shell that was closed before the repair and faced outwards there, with a loose lid too. A void that faced inwards, and one that missed a face, get no message. The reply lists the faces in `solids_made_voids`.
>
> These messages and the one on loose faces are translated in the window for all languages. Scripts still read them in English.

## Replies to the review threads

- **5114573460**: Right. The report and the warning of the Repair step now say when it could not be told whether a closed shell is a void, and the shells that can be told are still placed. `a_shell_that_may_be_a_void_is_named` and `a_shell_that_can_be_told_is_a_void_beside_one_that_cannot` fail without it.
- **5114573465**: Done. The test now compares the faces named with the sheet's own faces, in order.
- **5114573462**: Done. The length is worked out in solidcore (`rim_turn::view_area`), and the adapter only compares it with the area.

## Changes to the PR text

- In "Change", add: the repair warns when it could not be told whether a closed shell is a void, and when it made a solid with faces pointing outwards a void (`maybe_voids` and `solids_made_voids` in the reply).
- In "Validation", add the two designs saved by 0.79.0 and the numbers below.

## Tests

All on the commit's code:

- `solidcraft-kernel-solidcore`: 286 tests of repair, stitch, surfaces and distances pass, 1 is marked ignored in the project.
- `solidcraft-engine`: 560 tests of repair, the two saved designs, command schemas and hostile parameters pass.
- `solidcraft-doc`: 103 tests of repair, loose faces and import pass, 1 is marked ignored in the project.
- `solidcraft-ui-egui`: 201 tests of translations and repair pass. One new test runs a repair with a loose lid and a solid in the part, and reads both warnings in German.
- `solidcraft-kernel-api`: all tests pass. `solidcore-kernel` and `solidcore-ops`: 4 tests each of the changed functions pass.
- Clippy with warnings as errors and all targets for the eight changed crates and `solidcraft-kernel`: clean.
- `cargo fmt --all --check`, `lists`, `app-geometry`, `layers` and `mesh-decisions` pass.
- With the two new reports switched off, the three new kernel tests fail.

Not run: the full `cargo xtask ci`, the web build, and the app itself after this change, so there are no new pictures. The translations were not read by native speakers.

## Für die Projektzentrale

- Beim Hohlraum-Entwurf wird der gespeicherte Körper behalten und nicht durch den neu gebauten ersetzt. Der Hinweis mit beiden Volumen kommt. Soll der Entwurf nach dem Öffnen direkt 3400 mm³ zeigen, braucht es einen Entwurf aus einer verknüpften STEP-Datei.
- Ein nicht bestimmbarer Hohlraum führt zur Warnung, nicht zur Ablehnung. Das folgt dem Kommentar von bherbruck und weicht von der ersten Vorgabe der Zentrale ab.
