# PR 44442: Bericht zu den drei Bot-Hinweisen

Commit f98c702e6728c0221d51f14fe47209dc8022b1bc, direkt auf ec04166b575fed07ce131143f8bc9129617c03f6. Er ist nur über den Sitzungszweig `claude/gallant-darwin-tgjgrq` erreichbar. Der PR-Zweig `claude/rib-round-top` ist unverändert.

Alle drei Hinweise treffen zu und sind behoben. Zu jedem gibt es einen Test, der ohne die Korrektur scheitert.

## 5097352321: Bogenrippe in geraden Stücken mit runder Oberkante

Trifft zu. Ohne Schräge merkte sich `rib_path` die Quellkurven nicht, und die Rundung fand die Seiten der Wand nicht.

- Die Quellkurven werden jetzt auch bei einer Rundung gemerkt (`crates/doc/src/eval_more.rs`), wie vorgeschlagen.
- Test `a_rib_along_an_arc_in_straight_pieces_has_its_top_rounded_too`: Viertelkreis, `whole_curves` false, Radius 1 mm. Die Rundung nimmt denselben Anteil weg wie am Querschnitt.

## 5097352328: Kopien, deren Stütze verschoben und dann entfernt wurde

Trifft zu und lässt sich mit Muster und Spiegelung nachstellen. Der Körper von damals bekam keine Lage, weil es ihn jetzt nicht mehr gibt.

- Die Lagen kommen jetzt aus demselben Stand vor der Rippe wie die Wände (`crates/doc/src/eval.rs`). Der Zweig für Rippen mit eigener Richtung macht das schon so.
- Test `copies_of_a_rib_on_a_moved_part_that_is_gone_keep_its_round_top` in `crates/engine/src/frames_tests.rs`: Spiegelung und Rechteckmuster, geprüft wird das runde und das scharfe Ende von Original und Kopie.

## 5097352332: Körper zwischen den Stützstellen einer gebogenen Oberkante

Trifft zu. Ein Stift mit 0,1 mm Radius auf der Oberkante wurde bei 11 und 11,5 von 32 Schritten übersehen und die Kante gerundet, bei 11,25 richtig abgelehnt.

- Statt mehr Stützstellen gibt es jetzt den exakten Schnitt: Der Kern liefert jede Stelle, an der die Kante eine Fläche der Körper trifft oder verlässt (`curve_face_contacts`). Geprüft wird die Mitte jedes Abschnitts dazwischen, mindestens 32 Abschnitte.
- Neu sind `solidcore_ops::curve::meets_body`, `cad_geom::wall_top::stretches` und `Body::curve_meets`. Der Umfang blieb klein, deshalb ist es gleich ganz gelöst.
- Tests: `a_thin_pin_on_the_top_edge_of_a_wall_along_an_arc_is_seen` (Engine), `a_curve_meets_a_body_where_it_comes_onto_a_face_and_leaves_it` (`solidcore-ops`), `an_edge_is_parted_where_it_meets_the_solids_and_evenly` (`cad-geom`).
- Grenzen: Ein Abschnitt kürzer als ein Tausendstel der Wanddicke zählt nicht, wie bisher bei geraden Kanten. Kann der Kern für einen Körper keinen Schnitt berechnen, gelten für ihn die 32 gleichmäßigen Abschnitte.

## Was lief

Die Testläufe liefen auf einem lokalen Probestand aus diesem Commit und den Zweigen zu 44749 und 44750 (Basis main 4ef038ed4f), damit nur einmal gebaut werden musste.

- Rib- und Web-Tests der Engine samt dem neuen Test aus `frames_tests.rs`: 137 bestanden, 0 fehlgeschlagen. Ohne die Korrekturen scheitern die drei neuen Tests zu diesem PR.
- `solidcore-ops`, Tests von `curve` und `stop`: 65 bestanden. `cad-geom`, Tests der Wand-, Ebenen- und Extrude-Module: 118 bestanden. `solidcraft-kernel-solidcore`: 532 bestanden, darunter die zu Kurven und Wänden.
- Clippy mit `-D warnings`: `cad-geom`, `solidcore-ops`, `solidcraft-kernel-solidcore`, `solidcraft-kernel`, `solidcraft-doc` mit Tests. Für die Engine-Tests als verkleinerte Datei war der erste Lauf wertlos, weil die Datei alle Lints abschaltete. Der zweite Lauf mit Lints hat in den neuen Tests keinen Befund.
- Auf dem Commit selbst: `cargo check` für die Engine und die neuen Tests, rustfmt für die geänderten Dateien, `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`. Alles ohne Befund.

## Was nicht lief

- Auf dem Commit allein, ohne die anderen beiden Zweige, wurden keine Tests ausgeführt.
- Die Tests von `solidcraft-doc`, die übrigen Tests der Engine, die Fenster-Tests, der wasm-Bau. Das macht die CI.
- Clippy für alle Engine-Tests zusammen: vom System beendet, der Speicher reicht nicht.

## PR-Beschreibung

Im Abschnitt „Also covered“ würde ich einen Punkt ergänzen:

> - A thin part that stands on a curved top edge is seen wherever it stands: the edge is parted where it exactly meets the solids round it.

Im Abschnitt „Validation“ ändern sich zwei Zeilen:

- „84 passed, 0 failed. 13 of them are new“: Es kommen drei neue Tests dazu, also 87 und 16. Die 87 wurden nicht als eigener Lauf gezählt, sie sind Teil der 137.
- „`cad-geom`: … 39 in all, 4 of them new“: 40 und 5, gerechnet und nicht als eigener Lauf gezählt. Neu dazu kommt `solidcore-ops`: ein Test für `meets_body`.

Sonst bleibt der Text richtig.

## Hinweis zum Zusammenführen

- Mit main 4ef038ed4f gibt es einen Konflikt in `crates/doc/src/model_cache.rs`: Beide fügen an derselben Stelle einen Eintrag hinzu, beide bleiben.
- Mit 44749 und 44750 gibt es darüber hinaus keinen Konflikt.
