# 44147 (Hole Access): der Bau scheitert nach dem Zusammenführen mit main

**Commit:** `eaa7ea0970338b92dbdbcffd1451fc8a024dc093`, direkt auf `ea246e20eae21b027b8cc6ba75bf9670b29c77f1`. Erreichbar nur über `claude/hopeful-feynman-ijgr2x`, nichts auf den PR-Zweig gepusht.

## Ursache

`ea246e20ea` allein baut. Die drei Fehler entstehen erst, wenn die CI den PR mit dem neueren main zusammenführt: Dort hat [tangency-labs/solidcraft#44035](https://github.com/tangency-labs/solidcraft/pull/44035) `Check.design` geändert (`3aa4422007`, auf main seit `4230b7547e`).

Die Zahl ist `Session::model_revision()`, der Stand des Modells. Eine Verschiebung, die noch nicht übernommen ist, und ihr Zurücksetzen bewegen Teile, ohne dass sich das Dokument ändert. Nur die Zahl zeigt dann, dass ein Ergebnis veraltet ist. Interference und Socket Reach vergleichen auf main deshalb beides, Dokument und Zahl.

## Änderung

- `dialogs_hole_access.rs`: Das Fenster merkt sich `Design` (Dokument und Zahl) und fragt `still_shown`, wie die beiden anderen Fenster. Das gilt für das fertige Ergebnis und für eine Prüfung, die noch läuft.
- `dialogs_assembly.rs`: der Typ `Design` mit `design_now` und `still_shown`, Zeile für Zeile wie auf main seit #44035. So baut der Commit für sich allein und auch zusammengeführt. Sobald main im PR-Zweig ist, verschwinden diese Zeilen aus dem Diff des PR.
- Neuer Test `hole_access_drops_an_answer_once_a_part_was_moved_and_put_back` in `dialogs_assembly_tests.rs`: Ein Teil wird verschoben und zurückgesetzt. Dokument und Lage sind danach wie vorher, nur die Zahl ist weiter. Ein fertiges Ergebnis und eines, das noch berechnet wird, werden verworfen. Kein vorhandener Test ist geändert.

## Geprüft

- `solidcraft-ui-egui` mit Tests gebaut (`--lib`), auf dem Stand des Commits. Tests mit den Filtern `hole_access`, `interference`, `socket_reach` und `dialogs_assembly`: 318 bestanden, 0 fehlgeschlagen, 3 ignoriert. Der neue Test ist dabei.
- Engine, Tests zu `hole_access` in `integration`: 26 bestanden, 0 fehlgeschlagen. Der Commit ändert an der Engine nichts.
- Mit main zusammengeführt (`838ec51f497287ec03b78cdeb81dac04f5c0b880`, `claude/up-main-1230b` im Fork): keine Konflikte. Clippy für `solidcraft-ui-egui` mit `--all-targets` und Warnungen als Fehler lief auf diesem Stand ohne Meldung durch. Damit ist das ganze Fenster-Crate samt Tests und Szenarien übersetzt geprüft, der Merge bricht dort sonst nichts. Der Stand ist nur lokal, er ist nicht gepusht.
- Nachgetragen: Clippy für `solidcraft-ui-egui` mit `--all-targets` und Warnungen als Fehler auf dem Commit allein, ohne main: sauber.
- Nachgetragen: `cargo xtask ui-containers`, `lists`, `layers` und `app-geometry` auf dem Commit allein: ohne Fehler.
- `cargo fmt --all -- --check`: sauber.

## Nicht geprüft

- Die Tests auf dem zusammengeführten Stand: nur mit Clippy übersetzt, nicht ausgeführt.
- Der neue Test ist nicht gegen den alten Code gelaufen, denn der alte Vergleich passt nicht mehr zum Typ. Er prüft selbst, dass sich am Dokument und an den offenen Verschiebungen nichts ändert, also nur die Zahl den Unterschied macht.
- Szenarien (ausgeführt), die ganze Testsammlung, der Bau für den Browser, andere Systeme als Linux.

## Hinweis

Der Commit trägt am Ende die Zeile `Claude-Session`. Sie kann beim Übernehmen entfallen.
