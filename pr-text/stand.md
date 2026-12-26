# Stand der Korrekturen zu den Hinweisen

- #41203 (Hinweise 1 bis 3): Kopf `6f520b5f561fe1795fe000e5928808a0db1f7c03`, drei Commits auf `5f40407086`.
- #41533 (Hinweise 4 bis 6 und der Alt-Satz im Bohrungsabschnitt): Kopf `6099234159316e3ffab221938f304a11528af363`, Fast-Forward von `593f49603c`, #41203 ist darin gemergt.

Alle sechs Hinweise sind umgesetzt und auf beiden Köpfen geprüft. Am Kopf von #41203 bestanden: `primitive` 128, `undo_` 192, `escape` 134, `typing` 32, `canvas::tests` 152, `dialog_drag` 1, `size_arrows` 1.

**Es fehlt nur noch der neue Hinweis zu #41533** (der gezogene Parameter verschiebt auch die Fläche der Bohrung): mit zwei Tests bestätigt, die am alten Stand scheitern. Die Lösung liegt auf dem Zweig (zwei Commits auf `6099234159`), Clippy für `solidcraft-engine` und `solidcraft-doc` ist sauber, die Tests mit der Lösung laufen noch.

## Antwortsätze

1. 5062198025 (#41203): Fixed in cd2113d48a: when letting go and Esc arrive in the same frame, the second one now waits for the next frame, so a pull that had ended keeps its value; a test covers both orders.
2. 5062198028 (#41203): Fixed in 7d179e6320: the guide now says that the end arrow changes the Pitch only with Size by on Revolutions and pitch, and the Height otherwise.
3. 5062198032 (#41203 und #41533): Fixed in 6f520b5f56 for the base shapes and in 7850707206 for the hole: both places now name the preference that lets Alt pull freely.
4. 5062198014 (#41533): Fixed in 2448f055ff: the Depth arrow, the check for overlapping handles and the outline shown while a hole is moved now read the pulled parameter's new value; a test pulls 6 mm to 8 mm and finds the arrow at 16 mm.
5. 5062198017 (#41533): Fixed in e02dd83e79: the pull now looks for the exit only in the bodies the command cuts, so bodies left out of Target Bodies and hidden bodies no longer count; the test uses your example and stops at 6 mm.
6. 5062198021 (#41533): Fixed in 2219075d62: the distance between the two seats is now kept along the axis and converted to the diameter, also for a hole with a fixed depth; the test uses your example and OK makes the hole.
