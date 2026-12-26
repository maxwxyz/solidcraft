# Stand

Diese Datei ist nur für die Übergabe zwischen den Sitzungen, sie gehört in keinen PR.

## 41532 (Shell, Dome, Bounding Solid): fertig zum Übernehmen

Voller Kopf: `e8df18b489c7db8659e42a266c23798085347cd7`. Das sind zwei Commits direkt auf `a7955a5ea0d0e0844c5bf2212af12add081667ef`, der PR-Zweig lässt sich also vorspulen. `main` ist nicht hineingemischt. Beide Commits sind über diesen Sitzungszweig erreichbar, `claude/shell-arrows-review` habe ich nicht angelegt.

| Hinweis | Commit | Antwortsatz |
| --- | --- | --- |
| 5062232300 | `0790f04c5893c9ef5718c932d75be4d63343b652` | Valid, fixed: a free pull, and one that stops at a face, now keeps its exact size when the value covers both sides, so a wall pulled towards zero stays at 0.002 mm instead of 0.00 mm, and pulls in steps are rounded as before. |
| 5062232306 | `e8df18b489c7db8659e42a266c23798085347cd7` | Valid, fixed: when a pull also changes a parameter, Shell and Dome now give the picked faces by name, so they follow a face the parameter moves, in the preview and on OK, for a new feature and in Edit Feature; a refused OK already left the parameter alone, and a new test now guards that. |

- Der erste Punkt wirkt auch auf ein symmetrisches Extrude und auf Muster, weil sie dieselbe Stelle benutzen: Freie Züge bleiben dort jetzt ebenfalls genau.
- Eine Fläche, deren Name nicht eindeutig zu ihr zurückführt, behält ihren Punkt. Für sie gilt das alte Verhalten.
- Nach dem Code (nicht gemessen) bleibt der Pfeil nach dem Loslassen bis zum OK dort, wo die Fläche vor der Parameteränderung war. Das habe ich nicht geändert.
- Neue Tests in `canvas/main_size_tests.rs`: `a_free_pull_of_a_wall_on_both_sides_is_not_rounded` und `a_feature_stays_on_the_face_the_pulled_parameter_moves` schlagen ohne die Korrektur fehl. `a_refused_ok_leaves_the_pulled_parameter_alone` besteht auch ohne sie: Ein abgelehntes OK hat den Parameter schon vorher nicht verändert. Bestehende Testzeilen sind unverändert.
- Gelaufen auf `e8df18b489c7db8659e42a266c23798085347cd7`: `main_size_tests` 20 von 20 bestanden. Auswahl aus der Fenster-Crate (Shell, Dome, Bounding Solid, `size_arrows`, `place_gizmo`, Canvas, Extrude, Muster, Ziehen, Undo, Dialoge): 2.437 Tests, 2.435 bestanden, 0 fehlgeschlagen, 2 als ignoriert markiert. Clippy `--all-targets -- -D warnings` für ui-egui, `cargo fmt --all -- --check` und xtask `app-geometry`, `layers`, `lists`, `mesh-decisions`, `ui-containers` ohne Befund.
- `dialog_drag_undo` hat keine eigenen Tests, das Modul wird über die Tests der Pfeile mitgeprüft. Die Engine ist nicht geändert.
- Nicht gelaufen: voller Testlauf, Browser-Bau, macOS, Windows, neue Bilder.

**41533 (Hole), nur gelesen, Stand 593f49603c, nicht ausgeführt:** Dort steckt dieselbe Ursache. `hole_params::split` stellt die Parameteränderung vor den Hole-Befehl, der die Position weiter als alten Punkt mitgibt. Verschiebt der Parameter die Fläche, liegt der Punkt nicht mehr auf ihr. Die Engine lehnt dann mit „`position` … is not on a face of a body“ ab, oder das Loch beginnt an der alten Stelle, wenn Richtung und Tiefe mitgegeben sind.

## 41666 (Undo nach dem Bearbeiten von Move/Copy, Issue 41665)

Ein eigener Commit auf diesem Sitzungszweig: `538ffb659df3d0ff2e6ca1620fda6a4903f1d0e9`. Er lässt sich ohne Konflikt auf `main` 950f1bcde1 übernehmen. Auf 950f1bcde1: 1.646 Fenster-Tests ausgewählt, 1.642 bestanden, 0 fehlgeschlagen, 4 ignoriert. Text: `pr-text/41666.md`. Engine: 853 ausgewählt, 852 bestanden, 0 fehlgeschlagen, 1 ignoriert. Format und xtask `app-geometry`, `layers`, `lists`, `mesh-decisions`, `ui-containers` ohne Befund. Clippy `--all-targets -- -D warnings` für Engine und ui-egui ohne Befund. Ohne den Fix schlägt der neue Engine-Test fehl (die Marke bleibt beim bearbeiteten Feature stehen). Den neuen Fenster-Test habe ich nicht ohne den Fix laufen lassen, den Fehler selbst habe ich vorher in der App auf d3f0f86edc gemessen. Fertig zum Übernehmen. Nicht gelaufen: voller Testlauf, Browser-Bau, macOS, Windows.

Der Vorschlag, den ersten vorhandenen Undo-Schritt zu behalten, passt nicht für Move/Copy mit Capture All Positions: `occurrence.move` mit `capture: false` legt keinen Undo-Schritt an, der erste vorhandene stünde also schon bei der verschobenen Komponente. Der Commit nimmt deshalb den Stand, nachdem die Marke zurückgesetzt ist und bevor der erste Befehl läuft. Für Align, Split Face, Skizzen-Move und `run_as_one_with_replies` in `crates/ui-egui/src/lib.rs` ist das derselbe Stand wie bisher, weil dort keine Marke zurückgesetzt wird.

 Die Bilder nach dem Undo liegen in `pr-text/bilder/`, in der laufenden App stimmen Marke, Lage und Volumen.
