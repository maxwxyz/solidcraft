# 44491: vier Bot-Hinweise zum gescheiterten Fadenstart

Commit: `5d07542aa2e34cb43962ac8a128cfe8fe363114d`, direkt auf `37015e4fe33512c0e3de1ef38e4d2072451a3f51`, nur über den Sitzungszweig `claude/keen-rubin-171tw3` erreichbar. Der PR-Zweig ist unberührt.

## Trifft die Ursache zu?

Ja, an allen vier Stellen. Der Fehler von `spawn` ging still verloren. Das war vor dem PR schon so: Er hat nur ausgetauscht, wer die Stapelgröße festlegt. Auf Linux und macOS verlangt ein Faden jetzt 8 statt 2 MiB Adressraum, auf Windows waren es schon vorher 8 MiB. Ein Scheitern ist damit bei knappem Adressraum etwas wahrscheinlicher, sonst bleibt es ein Ausnahmefall (Fadengrenze des Systems).

## Gemeinsame Lösung

`crates/ui-egui/src/worker.rs` kannte den Fall schon (#26214) und hat einen Testhelfer dafür. Dort neu:

- `spawn_job`: startet Arbeit an einem Auftrag, mit dem Stapel aus `kernel_thread` wie bisher. Gibt das System keinen Faden her, kommt der Auftrag mit dem Fehler zurück.
- `Starter`: dasselbe für Arbeit, die das Fenster in jedem Bild neu anfragt. Nach einem Fehlschlag wartet er zwei Sekunden bis zum nächsten Versuch und schreibt eine Zeile ins Protokoll.

## Je Hinweis

1. 5097123335, `also_export.rs`: Jedes Format, das nicht geschrieben wurde, wird jetzt gemeldet wie jeder andere gescheiterte Export, mit Dateiname und Grund. Die alten Dateien bleiben liegen, der Nutzer erfährt es aber. Der nächste Speichervorgang schreibt sie neu. Einen automatischen zweiten Versuch gibt es nicht. Der Grund ist wie die übrigen Meldungen dieser Datei ein englischer Engine-Text, es gibt keinen neuen Eintrag in den Sprachdateien.
2. 5097123346, `drawing_workspace/placement.rs`: Der Schlüssel wird nur bei gelungenem Start gemerkt. Er wird bei einem Fehlschlag gelöscht, sonst bliebe die Vorschau auch nach der Rückkehr zur vorigen Ansicht leer.
3. 5097123354, `home.rs`: Die Anfragen gehen zurück in `queued`.
4. 5097123366, `parts_gallery.rs`: Die Anfragen gehen zurück in `queued`, die leeren Einträge in `pictures` entstehen erst bei gelungenem Start.

Bei 2 bis 4 plant das Fenster den nächsten Versuch selbst ein, auch ohne Mausbewegung. In Nr. 4 zeichnet es dabei wie bisher alle 100 ms neu, ein Startversuch kommt nur alle zwei Sekunden.

## Was lief

Alles auf dem Commit oben, unter Linux.

- Fünf neue Tests: ein gescheiterter Start an jeder der vier Stellen und einer für den gemeinsamen Helfer. Der Fehlschlag wird im Test vorgegeben (vorhandener Helfer `worker::refused`), das System selbst bleibt unberührt. Die vier Tests an den Fundstellen scheitern, wenn dort die alte Behandlung wieder eingebaut wird.
- `solidcraft-ui-egui`, betroffene Bereiche (Fadenhelfer, Zeichnungen, Startseite, Teile, Speichern, Exporte neben dem Entwurf, Beenden): 969 bestanden, 0 gescheitert, 3 ignoriert.
- `solidcraft-engine`, Speichern und Exporte neben dem Entwurf: 41 bestanden, 0 gescheitert.
- Clippy mit `-D warnings` und `--all-targets` für beide Crates, rustfmt der geänderten Dateien, `cargo xtask` `lists`, `layers`, `ui-containers` und `wasm` (61 Crates bauen).

Nicht gelaufen: `cargo xtask ci`, die vollständigen Testläufe, macOS und Windows, ein echter Fadenmangel in der laufenden App.

## Sätze der PR-Beschreibung

Kein vorhandener Satz wird falsch. Zu ergänzen unter Change, nach der Liste der Hintergrundfäden:

> If the system has no room for such a thread, the work is no longer lost without a word. An export beside the design that could not start is reported like any other failed export. The drawing view preview, the Start page pictures and the part pictures are tried again after two seconds.

Unter Validation:

> On `5d07542aa2e34cb43962ac8a128cfe8fe363114d`: new tests for a thread that does not start, one for each of the four places and one for the shared helper; the four fail with the old handling. `solidcraft-ui-egui` changed areas: 969 passed, 0 failed, 3 ignored. `solidcraft-engine` saving and exports beside the design: 41 passed, 0 failed. Clippy with `-D warnings` and `--all-targets` for both crates, rustfmt, `cargo xtask` `lists`, `layers`, `ui-containers` and `wasm`.

Der Satz „All on `37015e4f...`" gilt für die alten Zeilen weiter, die neuen Zeilen nennen ihren Commit selbst.
