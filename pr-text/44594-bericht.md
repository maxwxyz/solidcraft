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

# Nachtrag: fünf Hinweise des Bots zu Kopf `7765b3bafb`

## Stand

Ein Commit direkt auf `7765b3bafb28b052a73118ce446fac17c7d551d3`: `9007f5a5186701277ee27ad496779b1a2acd6c2b`

Er ist über den Sitzungszweig `claude/trusting-keller-y506ht` erreichbar. Auf den PR-Zweig habe ich nicht gepusht, main ist nicht hineingemergt, auf GitHub ist nichts geschrieben. Alle fünf Hinweise treffen zu.

## Die Hinweise

1. **5096629446, Schmierfilm:** Trifft zu; der Film war zu dick angesetzt, weil die Grenze 0,7 für die Exzentrizität des kurzen Modells gilt, die volle Gleichung die Welle dort aber schon bei 0,752 sieht. Er wird jetzt durch 1,25 statt durch 1,2 geteilt.
2. **5096629416, leeres `bushing`:** Trifft zu; `basis` zählt jetzt auch, ob `bushing`, `clearance` und `film` verlangt sind. Gleiche getippte und gemessene Maße gelten weiter gleich.
3. **5096629435, verschwindende Länge:** Trifft zu; ein Abschnitt, dessen Ende nicht hinter seinem Anfang liegt, wird mit Namen des Feldes abgelehnt.
4. **5096629421, unendliche angepasste Lebensdauer:** Trifft zu; sie wird mit `too_large` abgelehnt, ebenso eine, die auf 0 abrundet.
5. **5096629426, Überlauf der Stunden:** Trifft zu; die Million wird erst zuletzt multipliziert. Das Beispiel ergibt jetzt 1,67e298 h.

## Herleitung zu Hinweis 1

Bei gleicher Last sieht das kurze Modell die Welle bei `s`, die volle Gleichung bei `e`. Der Film kommt um `(1 − s)/(1 − e) − 1` zu dick heraus. Der Wert wächst mit der Länge der Buchse und mit der Last. Er ist deshalb dort am größten, wo beide Grenzen erreicht sind, bei halber Durchmesserlänge und `s` = 0,7. Die volle Gleichung ergibt dort:

| Gitter | Verhältnis der Filme |
|---|---|
| 120 × 12 | 1,2129 |
| 240 × 24 | 1,2117 |
| 480 × 48 | 1,2115 |
| 720 × 72 | 1,2115 |

1,25 deckt das mit Abstand ab. Dass der Wert mit Länge und Last wächst, ist an vier Längen und je vier Stellen gerechnet, nicht allgemein bewiesen. Den Bereich enger zu fassen hätte Fälle abgelehnt, die sich mit dem größeren Abzug sicher beantworten lassen.

Im Beispiel des Bots nennt die Antwort jetzt 0,01209 mm statt 0,0126 mm; die geforderten 0,01255 mm bestehen nicht mehr (`under_required`). Das prüft ein Test, dazu einer bis zur letzten Last, für die ein Film genannt wird. `docs/shaft-and-bushing.md`, `scope.rs` und das Schema sagen dasselbe.

## Was lief

- solidcore, `cad-geom`, `machine_elements`: 27 bestanden, 0 fehlgeschlagen.
- Engine, Integrationstests `shaft_and_bushing` und `unit::schema::coverage_tests`: 44 bestanden, 0 fehlgeschlagen.
- Engine, Bibliothekstests (`hostile_params_never_panic`, `params::`, `cmd::tests::`, `schema::`, `control_pending`): 472 bestanden, 0 fehlgeschlagen.
- Clippy mit `-D warnings`: ohne Befund für `cad-geom` (alle Ziele) und für `solidcraft-engine` (Bibliothek und Integrationstests).
- `cargo xtask` lists, layers, app-geometry, mesh-decisions, maths-copies und skills, die Formatierung der geänderten Dateien und `git diff --check`: ohne Befund.

Nach diesen Läufen kam nur noch ein Satz in `docs/shaft-and-bushing.md` dazu (wann `basis` eine andere ist).

## Was offen ist

- Nicht gelaufen: das volle `cargo xtask ci`, `cargo fmt --check` über den ganzen Arbeitsbereich, die Tests der Oberfläche und des MCP-Servers, wasm und die Tabelle in der CLI. Den Wert 0,02 mm in der Tabelle hat der Integrationstest gemessen, nicht die CLI.
- Der Commit liegt nicht auf dem PR-Zweig. Solange er dort fehlt, gilt Hinweis 1 für den PR weiter: Er lässt einen Film bestehen, den es nicht gibt.

## Sätze der PR-Beschreibung, die sich mit dem Commit ändern

1. Bisher: "This closed solution comes out up to a fifth too thick against a solution of the whole flow equation (a test does that comparison), so the value is given on the safe side."
   Neu: "This closed solution comes out up to about 21 % too thick against a solution of the whole flow equation (a test does that comparison up to the last load a film is named for), so a fifth is taken off."
2. Bisher: "and `basis` now covers choices such as `hypothesis` and `kind`."
   Neu: "and `basis` now covers choices such as `hypothesis` and `kind`, and whether `bushing`, `clearance` and `film` were asked for."
3. Bisher: "| half off centre: 0.05·(1 - 0.5)/1.2 | 0.020833 mm | the same |"
   Neu: "| half off centre: 0.05·(1 - 0.5)/1.25 | 0.02 mm | the same |"
4. Bisher: "14 new tests, and the bad-input test has 28 more calls."
   Neu: "14 new tests, and the bad-input test has 30 more calls."
5. Bisher: "26 tests of the formulas pass, 16 of them new here."
   Neu: "27 tests of the formulas pass, 17 of them new here."

In der Zeile zu den Testläufen werden aus 468 Tests 472. Der „head commit“ dort ist dann `9007f5a518`; nicht wiederholt wurden darauf die Tests des MCP-Servers und der Oberfläche, Clippy für `solidcraft-ui-egui` und wasm.

`pr-text/36659-2.md` habe ich nicht geändert, damit der Text zum Stand des PR-Zweigs passt.
