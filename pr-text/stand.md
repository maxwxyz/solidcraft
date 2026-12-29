# 37694 (Draft 44056): Wandwinkel der Stufenbohrung

**Fertig.** Kopf `c677c25f4c93f4cbaf6657461856214202cf1a44`, ein Commit und Fast-Forward auf `add0f35f7ab00ee7ae4f9e5952830b9747f49663` (Kopf von `claude/counterbore-draft`), Grundlage `main` `5bd6eb14b8`. Der Baum dieses Sitzungszweigs ist dieser Kopf plus `pr-text/`. PR-Text: `37694.md`, Bilder: `bilder/37694-*.png`.

Auf `claude/counterbore-draft` fehlt nur der letzte Commit. Er ist nötig: Ohne ihn scheitert Clippy mit `-D warnings` an `solidcraft-ui-egui`. Alle Läufe mit Zahlen stehen im PR-Text unter Validation. 37693 ist nicht begonnen und wartet auf Freigabe.

Offen oder zu entscheiden:

- Teil platzieren (`parts.insert`): Ein Klick auf die schräge Wand selbst findet keine Bohrung, ein Klick auf die kleine Bohrung schon. Steht als bekannte Grenze im PR-Text.
- Mit #41533 zusammen: Der Pfeil für den Senkdurchmesser steht dann am Durchmesser des Absatzes, nicht am weiteren Rand. Der gezogene Wert stimmt.
- `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run` ist rot und steht nicht in `tests/KNOWN_FAILING_TESTS`. Im Testteil ist keine Bohrung. Der Test zählt links die zwei Merkmale vom Öffnen mit (4), rechts nicht (2). Ob er auf `main` rot ist, ist nicht gemessen.
- Der eine Kommentar am Issue war von hier nicht lesbar.
- Die vier übernommenen Commits auf `claude/counterbore-draft` haben als Committer nicht die noreply-Adresse aus der Regel.
- `sheet.convert` schneidet eine Stufenbohrung wie bisher in voller Breite durch, auch eine gerade. Nicht geändert.

Der Stand von #41533 liegt unverändert unter `a8596a58148a496f8a9167bef404a992adb8a63c`.

# Stand der Korrekturen zu den Hinweisen

- #41203 (Hinweise 1 bis 3): Kopf `6f520b5f561fe1795fe000e5928808a0db1f7c03`, drei Commits auf `5f40407086`. **Es fehlt nichts.** Bestanden: `primitive` 128, `undo_` 192, `escape` 134, `typing` 32, `canvas::tests` 152, `dialog_drag` 1, `size_arrows` 1.
- #41533 (Hinweise 4 bis 6, der Alt-Satz im Bohrungsabschnitt, der neue Hinweis zur verschobenen Fläche und `main`): Kopf `a8596a58148a496f8a9167bef404a992adb8a63c`, Fast-Forward von `593f49603c`; #41203 und `main` `7032f8a737` sind darin gemergt, `rotation_handle` bekommt `Increments::Automatic`. **Es fehlt nichts.**

## Läufe auf dem Kopf von #41533, nach dem Merge von `main`

- `solidcraft-ui-egui`: `hole` 387 (2 übersprungen), `place_gizmo` 169, `param` 252, `undo_` 193, `dialogs::` 535, `revolve` 74, `canvas::tests` 152, `rotat` 91, `size_arrows` 2, `dialog_drag` 1, `angle_plane` 2 bestanden, keiner gescheitert.
- `solidcraft-engine`, Bibliothek: `hole` 842 (3 übersprungen), `frames` 206, `schema::tests` 73 bestanden. Integration: `hole` 477 und `frames` 3 bestanden; gescheitert ist nur `sheet_3d_first::check_2_a_closed_tube_is_whole_with_a_warning_and_unfolds_once_slit`, der in `tests/KNOWN_FAILING_TESTS` steht.
- Clippy für `solidcraft-doc`, `solidcraft-engine` und `solidcraft-ui-egui` (`--all-targets -D warnings`), `cargo fmt --all --check` und `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `maths-copies`, `raw-files`, `ui-text-ids`, `skills`: sauber.
- Nicht gelaufen: die ganze Testsuite, Web-Bau, Windows, macOS, neue Bilder.

## Für den PR-Text von #41533

- `solid.hole` nimmt für `position`, `to` und die Bezugskanten zusätzlich einen Punkt mit dem Namen dessen, worauf er liegt. Das Speicherformat bleibt gleich.
- `Test change: tests/units/length_fields.txt lists the two new points of solid.hole, position.point and to.point; no expected value changed.`
- Der Satz „not merged with the latest main“ und die Zahlen unter Validation sind überholt.
- Der Commit `c39895ad3e` allein baut nicht (ein Feld fehlte im Standardwert), `603efcaf96` behebt das.

## Antwortsätze

1. 5062198025 (#41203): Fixed in cd2113d48a: when letting go and Esc arrive in the same frame, the second one now waits for the next frame, so a pull that had ended keeps its value; a test covers both orders.
2. 5062198028 (#41203): Fixed in 7d179e6320: the guide now says that the end arrow changes the Pitch only with Size by on Revolutions and pitch, and the Height otherwise.
3. 5062198032 (#41203 und #41533): Fixed in 6f520b5f56 for the base shapes and in 7850707206 for the hole: both places now name the preference that lets Alt pull freely.
4. 5062198014 (#41533): Fixed in 2448f055ff: the Depth arrow, the check for overlapping handles and the outline shown while a hole is moved now read the pulled parameter's new value; a test pulls 6 mm to 8 mm and finds the arrow at 16 mm.
5. 5062198017 (#41533): Fixed in e02dd83e79: the pull now looks for the exit only in the bodies the command cuts, so bodies left out of Target Bodies and hidden bodies no longer count; the test uses your example and stops at 6 mm.
6. 5062198021 (#41533): Fixed in 2219075d62: the distance between the two seats is now kept along the axis and converted to the diameter, also for a hole with a fixed depth; the test uses your example and OK makes the hole.
7. Moved face (#41533): Fixed in 73d059adc0, c39895ad3e and 603efcaf96: when a pull changes a parameter, the hole's place, its To Object and its reference edges are now given with the names of the faces and edges they lie on, so the hole starts on the face where the parameter has moved it; two window tests failed before with "is not on a face of a body" and pass now, for a new hole, in Edit Feature and in a turned component.
