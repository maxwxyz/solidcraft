# Stand der Korrekturen zu den Hinweisen

- #41203 (Hinweise 1 bis 3): Kopf `6f520b5f561fe1795fe000e5928808a0db1f7c03`, drei Commits auf `5f40407086`.
- #41533 (Hinweise 4 bis 6 und der Alt-Satz im Bohrungsabschnitt): Kopf `6099234159316e3ffab221938f304a11528af363`, Fast-Forward von `593f49603c`, #41203 ist darin gemergt.

Alle sechs Hinweise sind umgesetzt. Tests, xtask-Prüfungen, Formatprüfung und Clippy (ui-egui und cad-geom) sind am Stand von #41533 fehlerfrei. Es fehlen noch die Wiederholung der Bohrungstests nach dem letzten Format-Commit und ein eigener Testlauf auf dem Kopf von #41203.
