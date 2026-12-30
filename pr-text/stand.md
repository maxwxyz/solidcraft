# Stand

**37693 (PR 44292, Tasche hinter einer Blindbohrung): fertig.**

- Letzter Commit mit Code: `fe09a19c068779467da4bd99b1ed5059318eb251`, vier Commits auf `0adce69b7f` (Kopf von `claude/blind-hole-rear-recess`). Der Baum dieses Sitzungszweigs ist dieser Stand plus `pr-text/`. Auf den PR-Zweig wurde nicht gepusht.
- PR-Text: `37693.md`, Bilder: `bilder/37693-*.png`. Alle Läufe mit Zahlen stehen dort unter Validation.

Zu wissen oder zu entscheiden:

- Bohrspitze: Die Wand zählt ab der Spitze. Das Fenster sagt es, Begründung unter Rationale.
- Neue Zeilen nur mit gewählter Tasche: Das gilt für die zwei Maßfelder. Die Auswahl Far Side selbst steht jetzt bei jeder Blindbohrung im Fenster, sonst ließe sich die Tasche nicht wählen. Sie steht unter dem Schnittbild, damit Diameter bei normaler Fenstergröße sichtbar bleibt.
- Deutscher Text der Zeile Far Side geändert: „Gegenseite“ statt „Austrittsseite“ (`hole-far-side-seat.json`).
- Stufe in der Gegenfläche: Material hinter der Fläche auf der Achse bleibt stehen, wie heute bei der Senkung auf der Austrittsseite. Die Wand stimmt.
- Der Hinweis mit der Taschentiefe und die Ablehnungsgründe sind in allen Sprachen englisch, wie die übrigen Meldungen der Berechnung.
- `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run` ist rot wie bei 44056, ohne Bohrung im Test. Auf `main` nicht gemessen.
- Nicht gelaufen: gesamte Testreihe, Web, Windows, macOS.

**37694: Bild neu aufgenommen.** `bilder/37694-window-1280x720.png` zeigt das Fenster ohne die beiden Dialoge.

**Absturzbericht aus 37694: kein Absturz im Gebrauch, sondern durch das Beenden.**

- Meldung: `called Result::unwrap() on an Err value: Connection(IoError(Custom { kind: Other, error: UnknownError }))`
- Stelle: `vendor/winit/src/platform_impl/linux/x11/window.rs:1261` (`inner_size_physical`), aufgerufen aus `crates/window-gpu/src/painter.rs:678` (`paint_frame`).
- Schritte: App unter Xvfb starten, dann App (SIGTERM) und Xvfb im selben Moment beenden. Die App zeichnet beim Schließen noch ein Bild, ihr X-Server ist aber schon weg. Zweimal gezählt, beide Male genau zu meinen Beendigungen.
- Gegenprobe: erst die App beenden und warten, dann Xvfb. Danach gibt es keinen Absturzbericht mehr.
- Bleibt als kleine Schwäche: Fällt der X-Server weg, während die App schließt, gerät winit in einen Panic statt sauber zu enden. Ungesicherte Änderungen waren da schon für die Wiederherstellung gesichert.
