# Prüfung zu 44790: gleiche Auflagepunkte im Stability-Fenster

Geprüft: `f60b9ebd28f3adf996e17f344692eadf136f1925` (Zweig `claude/pruefung-44790-auflagen`) in einem eigenen worktree. Am Code ist nichts geändert, auf GitHub wurde nichts geschrieben.

**Ergebnis: Alles bestanden. Am ersten Auflagepunkt sind Raute, Ring und Pfeil weg.**

## Tests

`solidcraft-ui-egui`, Bibliothekstests, gebaut mit `--features solidcraft-io/trust-unknown-source`, Profil `ci` mit `opt-level = 0`.

| Filter | bestanden | gescheitert | übersprungen |
|---|---|---|---|
| `dialogs_assembly::stability::tests` | 6 | 0 | 0 |
| `dialogs_assembly` (alle, mit den 6) | 316 | 0 | 3 |

- Die drei übersprungenen sind Messungen mit `#[ignore]`: `weld_symbols_bench`, `bench_joint_glyph_plan_during_open_meshing`, `placed_geometry_pick_bench`.
- **Erster Durchgang der Gruppe:** Neben dem Linken der App scheiterten fünf Tests des Interference-Fensters. Einer nennt die Ursache: `inspect.clearance` fand 57 MiB freien Speicher statt der nötigen 256 (`dialogs_assembly_tests.rs:8080`). Bei den anderen vier fehlte das Ergebnis derselben Prüfung, ohne dass die Meldung den Grund nennt (Zeilen 8023, 8116, 8144, 8164). Ohne Bau daneben bestehen alle fünf, die Tabelle zeigt diesen Durchgang.

## Gegenprobe

`crates/ui-egui/src/dialogs_assembly.rs` auf den Stand davor (`5440fc30845`) gesetzt, neu gebaut, `dialogs_assembly::stability::tests`: 5 bestanden, 1 gescheitert. Rot ist genau `stability_draws_one_dot_per_support_without_a_joint_origin_on_the_first` mit „a picked support should only have a dot“ (`stability.rs:520`). Danach zurückgesetzt, `git status` leer.

## Weitere Prüfungen

- `cargo clippy -p solidcraft-ui-egui --all-targets -- -D warnings` (Profil `ci`): sauber.
- `cargo fmt --check`: sauber.
- `cargo xtask lists`: bestanden.

## Bild

`pr-text/44790-bilder/44790-supports.png`, 1280 x 720, aus der echten App unter Xvfb, gezeichnet über Vulkan mit dem Software-Treiber llvmpipe. Englisch, leeres Benutzerprofil, keine privaten Daten. Platte 24 x 12 x 6 mm ab dem Ursprung, keine Last. Die vier unteren Ecken sind per Mausklick gewählt, danach „Check stability“ geklickt.

- **Im Fenster:** Signed margin +6.000 mm, Tipping angle 63.435°, Limiting edge (0.00, 0.00) bis (24.00, 0.00), Total mass 2.229 g.
- **Im Modell:** blaues Polygon, projizierter Schwerpunkt, begrenzende Kante in Orange, vier Auflagepunkte.
- **Die vier Punkte zehnfach vergrößert verglichen:** gleiche blaue Punkte, kein Ring, kein Pfeil, keine Raute.

Beim Ansehen zu wissen:

- **Orange Flächen am ersten Punkt** sind die Ursprungsebenen, kein Rest des Gelenk-Symbols. Die App blendet sie ein, solange das aktive Feld auch Ebenen annimmt (`crates/ui-egui/src/lib.rs:5742`). Die Platte beginnt am Ursprung, deshalb liegen sie genau dort. Joint, Joint Origin und Measure sind davon ausgenommen (`lib.rs:5716`), Stability nicht. Das ist nicht Teil dieser Korrektur.
- **Kleine Dreiecke** an den Kanten der Unterseite sind die Fangpunkte der Auswahl.
- **Das Symbol unter dem Mauszeiger bleibt:** Beim Zeigen auf eine Ecke erscheint weiterhin Raute, Ring und Pfeil. Das ist laut Kommentar im Code so gewollt. Für das Bild steht die Maus neben dem Modell.
- Das Fenster ist nach oben geschoben. An seinem normalen Platz verschwindet „Tipping angle“ bei 720 Punkten Höhe unter dem Rand und ist nur durch Scrollen zu sehen.

## Nicht gelaufen

Die übrigen Tests von `solidcraft-ui-egui`, die Tests der Engine, wasm und `cargo xtask ci`.
