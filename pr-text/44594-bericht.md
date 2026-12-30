# Bericht: 44594, Korrekturen aus 44429 und Schritt 2 zu #36659

## Stand

Kopf für den PR-Zweig `claude/shaft-loads-and-bearing-life`: `57298e0d2d40be509cb38612afbf080bac2c2973`

Drei Commits auf `7006cd370d100684fe680e66d341b144aaf35389`, main ist nicht hineingemergt:

1. `7fee8f48aafeffb6307645f6856693ded4bce71b`: der vorhandene Claim, unverändert.
2. `2e0890397aee813a919519425c53ef3b2b65ff29`: die fünf Korrekturen aus dem Review von 44429, als eigener Commit.
3. `57298e0d2d40be509cb38612afbf080bac2c2973`: Schritt 2.

Er liegt nur auf dem Sitzungszweig `claude/trusting-keller-y506ht`. Auf 44429, auf den PR-Zweig von 44594 und auf GitHub habe ich nichts geschrieben.

## Die fünf Korrekturen aus 44429

`fa86e097deb9f35302e152b1475a0c8d5d110d21` war in meinem Stand schon enthalten, durch Cherry-pick auf den Claim als `2e0890397a`. Der Inhalt ist derselbe, geprüft mit `git diff` (kein Unterschied). Autor und Committer sind `6246609+maxwxyz@users.noreply.github.com`.

Eine Abweichung von der Bitte: Die Zeile `Claude-Session` steht noch in den Commits 2 und 3. Sie ist in dieser Sitzung vorgegeben, und nur Max selbst kann das ändern. Wer die Commits auf den PR-Zweig übernimmt, kann sie dort weglassen.

Satz für die Beschreibung:

> This also answers the review of #44429: the projected area and the sizes of a measured cylinder are worked out in solidcore, missing revolutions are named in `not_calculated`, typed values count to their last digit in `basis`, a measurement in the app reads a copy of the design, and `docs/shaft-and-bushing.md` names the unit of every result and every conversion.

Er steht schon in `pr-text/36659-2.md` unter „Change“.

## Was lief, alles auf dem Endstand

- Engine, Integrationstests `shaft_and_bushing` und `unit::schema::coverage_tests`: 44 bestanden, 0 fehlgeschlagen.
- Engine, Bibliothekstests (`hostile_params_never_panic`, `params::`, `cmd::tests::`, `schema::`, `control_pending`): 468 bestanden, 0 fehlgeschlagen.
- solidcore, `cad-geom`, `machine_elements`: 26 bestanden, 0 fehlgeschlagen.
- Oberfläche (`copy_read_audit`, `command_registry_requires`, `every_command`, `control_job`): 45 bestanden, 1 fehlgeschlagen, 2 übersprungen. Der Fehlschlag ist `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run`, in dieser Umgebung schon vorher rot und ohne Bezug zu dieser Änderung.
- MCP-Server, Tests der Skills: 14 bestanden, 0 fehlgeschlagen.
- Clippy mit `--all-targets -D warnings`: ohne Befund für `solidcraft-engine`, `solidcraft-ui-egui` und `cad-geom`.
- `cargo xtask` lists, layers, app-geometry, mesh-decisions, maths-copies, skills, ui-modules und kernel-cases --coverage: ohne Befund. Formatierung der geänderten Dateien: ohne Befund.
- wasm: `cargo check` von `solidcraft-engine` für `wasm32-unknown-unknown` ohne Fehler.
- CLI: 17 von Hand gerechnete Zeilen, alle stimmen mit der Antwort überein. Die Tabelle steht in `pr-text/36659-2.md`.
- Probe-Merge mit main `43ee6140b0068175ea6824fafd9ede283e1ab984`: keine Konflikte. Auf dem Merge-Ergebnis habe ich nichts gebaut.

## Was nicht lief

- Das volle `cargo xtask ci` und die übrigen Tests der Engine und der Oberfläche.
- `cargo xtask i18n`: nach 100 Sekunden abgebrochen, weil es dafür die CLI neu bauen wollte. Die Änderung hat keine neuen Texte in den Katalogen.
- Kein Start der App. Der Befehl hat dort keinen Knopf und zeigt nichts an.

## Was Schritt 2 nicht kann

- **Gespeicherte Berechnung und Geometrie aus bestätigten Werten** (Punkte 1 und 4 des Issues) bleiben offen, wie abgesprochen.
- **Lasten liegen in einer Ebene.** Kräfte in zwei Richtungen quer zur Welle nimmt der Befehl nicht an; das steht in `assumptions`.
- **Schmierfilm nur für Buchsen bis zur halben Durchmesserlänge** und bis 0,7 der Exzentrizität. Viele übliche Buchsen sind länger. Dann nennt die Antwort keinen Film und den Grund.
- **Beiwerte kommen vom Anwender:** x und y, Tragzahl, beide Lebensdauerbeiwerte, Ausdehnung, Viskosität und E-Modul haben keine Vorgabe.
- **PMI:** Maße aus einer STEP-Datei kommen heute nicht als Anmerkungen in den Entwurf zurück; der Import nennt sie in `pmi.not_read`. Der Test liest die Maße deshalb direkt aus der Datei und vergleicht sie mit den gemessenen Flächen. Der Rundlauf selbst ergibt dieselbe `basis` wie vor dem Export.
- `basis` zählt jetzt auch gewählte Optionen. Ein `previous` aus 44429 gilt deshalb einmal als veraltet.
