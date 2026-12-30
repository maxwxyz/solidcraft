# PR 44053: Stand zu den drei Bot-Hinweisen

Angehalten auf Wunsch des PR-Managers. Der PR-Zweig `claude/rib-root-thickness` steht unverändert auf 3d9846be5ab051de0cb534483ca28da343963ce5. Es laufen keine Builds mehr dazu.

## Klarere Meldung bei einem Netz als Stütze (5093581400)

Einen eigenen, fertig getesteten Commit nur für die Meldung gibt es nicht. Sie ist zusammen mit den beiden anderen Hinweisen entstanden und nur so getestet. Herausgelöst wäre sie ungebaut, deshalb liegt auf dem Sitzungszweig kein Code dazu.

Der gemeinsame Commit war schon gepusht, bevor die Nachricht zum Anhalten kam:

- Zweig `claude/rib-root-thickness-review` im Fork, Commit b5c0f7826adfef0f6c441eb4c3dd2ed16ebf7d27, direkt auf 3d9846be5a.
- Neue Meldung: "a face it meets has no exact surface to measure from, as on a mesh body. Convert the mesh to a solid first, or set the thickness at the sketch". Bisher stand dort, die Fläche sei nicht eben und rechtwinklig zur Zugrichtung.
- Für einen Folge-PR nur mit der Meldung reichen `ContactFace::Unmeasured` und `WallFoot::Unmeasured` in `solidcore/crates/cad-geom/src/extrude.rs`, der Zweig in `RibStand::foot` (`crates/doc/src/eval_more.rs`) und der Test `a_rib_held_at_its_support_says_that_a_mesh_cannot_be_measured`. Das muss dann eigens gebaut und getestet werden.

Derselbe Commit enthält auch:

- 5093581378, schmaler Streifen: Die Wand wird mit den exakten Körpern geschnitten, jede getroffene Fläche zählt.
- 5093581387, Kontaktpunkte: Die Rechnung liegt in solidcore.

## Geprüft

Auf einem lokalen Probestand aus 3d9846be5a und main 689d6462bb, nicht auf 3d9846be5a allein:

- Rib- und Web-Tests der Engine: 80 bestanden, 0 fehlgeschlagen. Beide neuen Tests scheitern mit der alten Abtastung.
- `cad-geom`: Tests von `extrude` bestanden, Clippy mit `-D warnings --all-targets` ohne Befund.
- Clippy ebenso für `solidcraft-kernel` und `solidcraft-doc` ohne Befund.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies` ohne neuen Befund.

## Nicht geprüft

- Nach dem Lauf der 80 Tests kamen noch Clippy-Korrekturen dazu (`det_hypot` statt `hypot`, ungelesenes Feld `RibCut::face` entfernt). Die Engine-Tests liefen danach nicht noch einmal.
- Die zwei Tests in `solidcraft-doc`, die `RibCut` füllen, sind angepasst und übersetzt, aber nicht gelaufen.
- Clippy für die Tests von `solidcraft-engine`: vom System mit SIGKILL beendet, kein Ergebnis.
- Die Threads im PR konnte ich nicht lesen, Grundlage war die Zusammenfassung der Projektzentrale.
