# Offener Hinweis zu 44945, Kopf 70b2cd258705d28f5642d36f783b10898019c144

## 5105122001 crates/ui-egui/src/file_load.rs, Antwort des Bots 5106747516

Am Code bestätigt, nicht nachgestellt: Ist „Wait for files to open“ aus und die Person gerade beschäftigt (Werkzeug oder Dialog offen), wählt `landing` für Kind::Open `Land::Behind`. `behind` ruft `incomplete_file::offer` nicht auf. Die Meldung fehlt dann ganz, nicht nur bei einem Link im Browser, sondern auch bei jedem normalen Öffnen durch eine Person.

Lösung: in `behind` die Meldung anbieten, wenn eine Person geöffnet hat (`reply` leer oder `by_person`), und sie dem neuen Tab zuordnen statt dem gezeigten. `offer` nimmt heute `app.docs.current_tab()`. Zwei Fälle testen: normales Öffnen und Link, jeweils mit offenem Dialog. Öffnen durch ein Programm bleibt still. Prüfen, ob eine schon offene Meldung eines anderen Tabs dabei verloren ginge.
