# Stand der Korrekturen zu den Hinweisen

- #41203 (Hinweise 1 bis 3): Kopf `6f520b5f561fe1795fe000e5928808a0db1f7c03`, drei Commits auf `5f40407086`. **Es fehlt nichts.** Bestanden: `primitive` 128, `undo_` 192, `escape` 134, `typing` 32, `canvas::tests` 152, `dialog_drag` 1, `size_arrows` 1.
- #41533 (Hinweise 4 bis 6, der Alt-Satz im Bohrungsabschnitt, der neue Hinweis zur verschobenen Fläche und `main`): Kopf `e7667698d96ef451aaaa2251259ff6f960f0e965`, Fast-Forward von `593f49603c`; #41203 und `main` `7032f8a737` sind darin gemergt, `rotation_handle` bekommt `Increments::Automatic`. **Es fehlen** nur noch die Engine-Tests (`hole_tests`, `hole_face_tests`, `frames`), sie werden gebaut. Auf diesem Kopf sauber: Clippy für `solidcraft-doc`, `solidcraft-engine` und `solidcraft-ui-egui` (`--all-targets -D warnings`) und `cargo fmt --all --check`; bestanden: `hole` 387, `place_gizmo` 169, `param` 252, `undo_` 193, `dialogs::` 535, `revolve` 74, `canvas::tests` 152, `rotat` 91, `size_arrows` 2, `dialog_drag` 1, `angle_plane` 2.

## Antwortsätze

1. 5062198025 (#41203): Fixed in cd2113d48a: when letting go and Esc arrive in the same frame, the second one now waits for the next frame, so a pull that had ended keeps its value; a test covers both orders.
2. 5062198028 (#41203): Fixed in 7d179e6320: the guide now says that the end arrow changes the Pitch only with Size by on Revolutions and pitch, and the Height otherwise.
3. 5062198032 (#41203 und #41533): Fixed in 6f520b5f56 for the base shapes and in 7850707206 for the hole: both places now name the preference that lets Alt pull freely.
4. 5062198014 (#41533): Fixed in 2448f055ff: the Depth arrow, the check for overlapping handles and the outline shown while a hole is moved now read the pulled parameter's new value; a test pulls 6 mm to 8 mm and finds the arrow at 16 mm.
5. 5062198017 (#41533): Fixed in e02dd83e79: the pull now looks for the exit only in the bodies the command cuts, so bodies left out of Target Bodies and hidden bodies no longer count; the test uses your example and stops at 6 mm.
6. 5062198021 (#41533): Fixed in 2219075d62: the distance between the two seats is now kept along the axis and converted to the diameter, also for a hole with a fixed depth; the test uses your example and OK makes the hole.
