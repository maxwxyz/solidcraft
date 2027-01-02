# Stand 46772, 46796, 46886, 46718

Keiner der vier ist fertig. Angehalten auf Anweisung, der Bau der App wurde vor dem Ende beendet.

**Gilt für alle vier**

- Die vier Köpfe (b304ef07cf, a90a6b98f2, 0d68e94b5b, a63a43b7dd) lassen sich lokal ohne Konflikt in main 8b7fdc3168 mergen. Ob das Ergebnis baut, ist nicht bekannt.
- Nicht gelaufen: App-Bau bis zum Ende, alle Tests in engine, doc und ui-egui, Clippy für diese Crates, xtask app-geometry, layers, mesh-decisions und lists.
- Es gibt keine Bilder, weder vorher noch nachher.
- Die PR-Texte sind Entwürfe aus dem Lesen der Diffs. Validation und Screenshots fehlen. Aussagen zum Verhalten in der App sind nicht in der App geprüft.

**Je PR**

- **46772:** Diff gelesen, ein Fehler gefunden und behoben, Patch `46772-wip.patch` gegen b304ef07cf. Fehler: Bei Blick genau über eine Ecke (Isometrie) sind zwei Ansichten gleich nah, und die gespeicherte Richtung der längsten Kante entschied. Jetzt entscheidet die übliche Ausrichtung. Geprüft auf b304ef07cf mit Patch: `cargo test -p cad-geom --lib view_orientation` 6 bestanden, davor scheiterte der neue Test mit der alten Auswahl (5 bestanden, 1 gescheitert); `cargo clippy -p cad-geom --all-targets -- -D warnings` sauber; `cargo fmt --check -p solidcraft-engine` ohne Ausgabe. Nicht gebaut und nicht gelaufen: die Änderung in `view_navigation.rs` und der neue Engine-Test `normal_to_from_over_a_corner_does_not_depend_on_the_edges`. Offen: „Changes a default: no“ entscheiden. Ist die längste Kante schräg, dreht Look At jetzt auch eine aufrechte Ansicht, vorher blieb sie aufrecht.
- **46796:** Diff gelesen, kein Fehler gefunden, kein Patch. Nichts gelaufen. Offen: Der Fall mit Mittellinie aus dem Issue ist nicht geprüft, auch nicht, ob main ihn schon kennt. Der Satz im PR-Text zur alten Meldung beim dritten Profil stammt aus dem Code.
- **46886:** Diff gelesen, kein Fehler gefunden, kein Patch. Nichts gelaufen. Part of #39319. Offen: Klick auf den Rand mit eingeschalteten Snap Points ist nur im Code angesehen, nicht geprüft. Bei mehreren Kopien eines Teils wird der Klick abgelehnt, das steht im PR-Text.
- **46718:** Diff gelesen, kein Fehler gefunden, kein Patch. Nichts gelaufen. Part of #36626. Offen: Die Liste der offenen Punkte im PR-Text mit dem Issue abgleichen.

**Ideen für die Bilder**

- 46772: Quader 40 × 20 × 10 mm, Vorderseite im Hochformat, etwa 10° verdreht, dann Look At.
- 46796: Zwei Quadrate mit 6 mm Seite, Punkt auf die nächste Ecke ziehen, Ecke stark vergrößert. Dazu die Meldung beim dritten Profil.
- 46886: Nur ein Zylinder, Snap Points aus, XY um Y um 90° gedreht, Pivot auf dem oberen Rand.
- 46718: Quader 80 × 40 × 30 mm mit Bohrung ⌀8 mm, Position ⌀0.1 am Durchmessermaß, „Show saved zone“.
