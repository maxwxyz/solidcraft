# PR 44306, Befunde des Bots: Bericht

Commit: `273a55e44a4a6eb929f9ef2bc93c3443cba84d0f` (ein Commit auf `e1fde262b91bf43ffb1eff64919d9ff5657fc65d`, ohne Merge von main). Er ist über den Sitzungszweig `claude/bold-bohr-uqo4rm` erreichbar.

## Befunde

1. **5095680114**: trifft zu. `motion.motor_check` hat jetzt seine Zeile in `tests/kernel-cases/EXEMPT`.
2. **5095680125**: trifft zu. Der Befehl ist in `REGISTRATIONS` als nicht interaktiv eingetragen, `xtask/viewport-legacy.txt` ist unverändert.
3. **5095680108**: trifft zu. Verfügbarer Strom und verfügbares Drehmoment kommen jetzt aus dem Bereich, der Spannung und Spitzenstrom zugleich einhält. Ist er leer, sind beide Werte `null` (in der CSV leer) und eine Warnung sagt es.
4. **5095680135**: trifft zu. Die Leistung wird je Achse mit Vorzeichen integriert, erst danach wird der negative Teil genommen. Für +12 W auf -8 W in 1 s sind es 1,6 J.
5. **5095680144**: trifft zu. Die Rückspeisung beginnt im selben Beispiel bei 0,6 s. Nimmt die Versorgung sie auf, bleibt die Liste leer.
6. **5095680150**: trifft zu. Zwei gleiche Motornamen oder der Name `supply` werden mit einer Meldung abgelehnt, die sagt, was zu ändern ist.
7. **5095680155**: trifft zu. Die Seite nennt jetzt `axes[].samples[].copper_loss_w` mit `include_samples: true` und die exportierte Datei als Fundorte der Verlustwerte.
8. **5095680102**: trifft nicht zu, nichts geändert. `needs_attribution` in `xtask/src/assets.rs` (Zeilen 81 bis 83) nimmt alles unter `assets/locales/pending/` ausdrücklich aus, eine Zeile in ATTRIBUTION ist dort nicht verlangt.

Für 3 bis 6 gibt es Tests mit den genannten Zahlen.

## Gelaufen

Alles auf dem Stand des Commits, Linux, Profil `ci`:

- `solidcraft-dynamics`: 94 Tests bestanden.
- `solidcraft-engine`: 12 Tests zu `motor_check` und 3 Vertragstests (`motion_motor_check`) bestanden.
- `solidcraft-ui-egui`: `command_registry_requires_classified_tool_modes_and_inputs` bestanden.
- Clippy mit `-D warnings`, alle Ziele, für `solidcraft-dynamics`, `solidcraft-engine` und `solidcraft-ui-egui`: ohne Befund.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `kernel-cases --coverage`: bestanden.

## Nicht gelaufen

- `cargo xtask ci` als Ganzes, der wasm-Build und die übrigen Tests des Workspace.

## Überholte Sätze der PR-Beschreibung

- Unter „Motors“: „the current and torque there is“ braucht den Zusatz, dass beide `null` sind, wenn kein Strom beide Grenzen einhält.
- Unter „One supply for all axes“: Es fehlt, dass Motoren verschieden heißen müssen und keiner `supply` heißen darf.
- Unter „Validation“: Die Zeile „Commit `e1fde262…`“ und die Testzahlen (dynamics 11, „Nine of them are the new command's own“) gelten für den alten Stand. Die Zahlen oben ersetzen sie.
- Die Tabelle der erwarteten Werte kann zwei Zeilen dazu bekommen: +12 W auf -8 W in 1 s gibt 1,6 J zurück, ab 0,6 s. Kt = Ke = 0,1, 2 Ω, 12 V, 200 rad/s, -0,1 N·m, Spitze 1 A: kein möglicher Strom (die Spannung verlangt -16 bis -4 A).
