# Stand

**37693 (PR 44292, Tasche hinter einer Blindbohrung): in Arbeit.**

- Eigener Stand ab `0adce69b7f`, lokal `r44292`. Gepusht wird nur auf den Sitzungszweig `claude/charming-meitner-h28kun`.
- Geschrieben: `far: {type: recess, diameter, wall}` in Modell, Auswertung, Befehl, Schema, Hole-Fenster, Voreinstellungen, Handbuch und Tests. Baut. Das Beispiel ergibt 4523,540 mm³ bei 12 mm und 5223,009 mm³ bei 14 mm. Läufe und Bilder folgen.

**37694: Bild neu aufgenommen.** `pr-text/bilder/37694-window-1280x720.png` zeigt das Fenster ohne die beiden Dialoge.

**Absturzbericht aus 37694: kein Absturz im Gebrauch, sondern durch das Beenden.**

- Meldung: `called Result::unwrap() on an Err value: Connection(IoError(Custom { kind: Other, error: UnknownError }))`
- Stelle: `vendor/winit/src/platform_impl/linux/x11/window.rs:1261` (`inner_size_physical`), aufgerufen aus `crates/window-gpu/src/painter.rs:678` (`paint_frame`).
- Schritte: App unter Xvfb starten, dann App (SIGTERM) und Xvfb im selben Moment beenden. Die App zeichnet beim Schließen noch ein Bild, ihr X-Server ist aber schon weg. Zweimal gezählt, beide Male genau zu meinen Beendigungen.
- Gegenprobe: erst die App beenden und warten, dann Xvfb. Danach gibt es keinen Absturzbericht mehr.
- Bleibt als kleine Schwäche: Fällt der X-Server weg, während die App schließt, gerät winit in einen Panic statt sauber zu enden. Ungesicherte Änderungen waren da schon für die Wiederherstellung gesichert.
