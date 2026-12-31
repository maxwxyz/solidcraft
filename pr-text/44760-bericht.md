# PR 44760 (#44749): Bericht zu den fünf Hinweisen

Commit: `29716846251eaff3e906ca6735688bf9abde9152`, direkt auf 1f0860d715c42dedd01687c2dffaea0328dbcbe4. Er liegt nur auf dem Sitzungszweig `claude/gallant-darwin-tgjgrq`, erreichbar als zweiter Elternteil des Commits mit diesem Bericht. main ist nicht gemergt. Alle fünf Hinweise treffen zu und sind behoben. Zusammen mit a4e711df96 (44761) gibt es keinen Konflikt.

## Je Hinweis

- 5101988163: Fixed: a body that only the longer wall meets is now passed on for the check of the wall's ends, so a wall that ends in the gap between two posts that are not joined builds.
- 5101988184: Fixed: the overlap is now also limited by the exact least depth of the material behind the face, so a narrow lip between two of the 33 samples is no longer missed.
- 5101988173: Fixed: the face the wall ends past is chosen from the faces the wall meets, and the wall is cut once instead of trying up to 16 faces in turn.
- 5101988179: Fixed: how far a curve reaches along a direction is now a kernel primitive, the plane maths is in cad-geom, and solidcore-ops only decides and calls them.
- 5101988158: Fixed: the size of the bodies now comes from the existing `Aabb3::diagonal()`.

## Was sich dadurch ändert

Hinter 5101988173 steckte auch ein falsches Ergebnis. Lag neben einem Loch eine V-Nut, endete die Wand 1 mm unter der Oberseite und überbrückte die Nut. Im Beispiel waren das 574,28 statt 593,27 mm³. Jetzt läuft sie bis in die Nut, wie bei Direction Normal.

Eine Ablehnung bleibt: Eine geneigte Wand über zwei verschieden hohen Flächen, die beide ein eigenes Loch haben, kann nicht hinter einer einzigen Fläche enden. Sie wird abgelehnt, wie vor dem PR jede Wand über einem Loch. Gerade nach unten wird sie gebaut. Was der PR-Kopf aus dem geneigten Fall macht, habe ich nicht geprüft.

## Geprüft auf dem Commit selbst

- Neue Tests, die ohne die Korrektur scheitern: `a_wall_does_not_come_out_of_a_thin_lip_round_a_hole`, `a_wall_ends_in_a_hole_and_goes_on_to_a_groove_beside_it` und der erweiterte `a_wall_ends_in_an_opening_only_where_the_bodies_go_on_beyond_it` in `solidcore-ops`, `a_wall_along_a_vector_ends_between_two_posts_and_goes_on_to_a_groove` in der Engine. Der Gegenversuch lief auf Probeständen mit dem alten Code, nicht auf dem PR-Kopf selbst.
- 5101988179 und 5101988158 ändern kein Ergebnis. Dafür gibt es Tests der neuen Funktionen, aber keinen, der vorher scheiterte.
- `cad-geom`: alle 1207 bestanden, einer ist dort abgeschaltet. `solidcore-kernel`, `curve_folds`: 6 bestanden. `solidcore-ops`, `stop` und `curve`: 145 bestanden. `solidcraft-kernel-solidcore`, Auswahl nach Wand, To Next, Extrude, Trimmen und Kurven: 701 bestanden.
- Engine, alle Rib- und Web-Tests als verkleinerte Testdatei: 118 bestanden.
- Clippy mit `-D warnings`: `cad-geom`, `solidcore-kernel` und `solidcore-ops` mit Tests, `solidcraft-kernel-solidcore` mit Tests, `solidcraft-doc` ohne Tests und die verkleinerte Engine-Testdatei. Kein Befund.
- `cargo xtask lists --check`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies` und der Panik-Abgleich `check_panic_sites.py` gegen den PR-Kopf: keine neuen Stellen. rustfmt.

## Nicht gelaufen

- Die übrigen Tests von `solidcore-kernel`, `solidcraft-kernel-solidcore` und der Engine, die Tests von `solidcraft-doc`, die Fenster-Tests, wasm und die Goldens.
- Clippy für die ganze Engine samt Tests, dafür reicht der Speicher hier nicht.
- Ein Probe-Merge mit dem heutigen main.
