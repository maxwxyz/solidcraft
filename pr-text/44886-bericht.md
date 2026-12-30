# 44886 (#44849): vier Bot-Hinweise

Commit `c21095d7bcf9b90302691593169d57c944a3da0b`, direkt auf `ff449be4a2e730ca96883bb589cc612db95c1272`. Alle vier Hinweise treffen zu, 5100985273 und 5100985283 sind vor der Korrektur mit einem scheiternden Test nachgestellt.

**Vor einem Push noch zu tun:** Tests und Clippy mit dem echten Kernel sind für diesen Commit nicht gelaufen, siehe unten.

## Je Hinweis

- **5100985273:** Equations that turn at the same place are now met with one common step, so the way is no longer taken twice; `equations_that_turn_together_share_their_way` covers a repeated distance, distances of 10 and 5 mm on one line, and stretched links with two more distances over them, and the sketch test `a_distance_that_can_only_just_be_kept_is_met_at_its_one_place` has the case of the finding (8.4e-5 mm off before, now within 1e-9 mm).
- **5100985283:** A distance a hair longer than the shortest has a solution on each side of the foot, and the point now goes to the one on its own side and not to the foot between them; `a_solution_beside_the_foot_is_met_and_not_the_foot` checks this for 1e-12 to 4e-10 mm over.
- **5100985266:** The multiplications of taking the gradients apart, and of every later projection, are asked for from the budget before they are done; `its_own_arithmetic_counts_as_work` and `settling_asks_for_its_arithmetic_before_it_does_it` check the amount, and that a refusal leaves the points where they were.
- **5100985262:** `a_distance_a_little_off_the_end_of_its_reach_is_not_taken_there` now also requires the signed offset from the foot, on the side of the start, to be more than half of the expected one; for 5e-10 mm over, the point is now 2.1e-10 mm from its place.

## Abweichung vom Vorschlag

Bei 5100985283 schlägt der Bot vor, das Minimum abzulehnen. Dann bliebe der Punkt, wo der Löser aufhört, bis zu 1.4e-4 mm neben der Lösung. Er geht stattdessen auf die Lösung seiner Seite. Näher als etwa 2e-6 mm am Fußpunkt (bei 10 mm) verdeckt die Rundung den Unterschied, dort gilt weiter der Fußpunkt.

## Gelaufen, auf Linux

- `cargo test -p cad-geom --lib turning_point`: 9 bestanden. Dazu eine Probe mit 20.000 Zufallslagen (Längen 0,01 bis 100 mm, nicht im Commit): am Fußpunkt höchstens 3,6e-12 der Länge daneben. 51 Lagen mit Längen unter 0,03 mm und einem zweiten Abstand blieben unverändert, weil die Gleichungen dort nicht mehr als abhängig gelten.
- `cargo test -p solidcraft-sketch --no-default-features --lib` (ohne echten Kernel): 1029 bestanden, 116 gescheitert. Es sind dieselben 116 wie auf der Basis; sie brauchen den echten Kernel. Danach nur `sin` und `hypot` in Testcode ersetzt und `line_circle_tests` und `reach` wiederholt: 20 bestanden.
- Clippy mit `-D warnings` für `cad-geom` (alle Ziele) und `solidcraft-sketch` (ohne echten Kernel), `cargo fmt`, `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `raw-files`, `licences --check`: sauber.

## Nicht gelaufen

- `cargo test -p solidcraft-sketch --lib` und Clippy mit echtem Kernel, `cargo test` für Doc und Engine. Für `ff449be4a2` waren sie grün.
- Die Zeitmessung mit `solve_bench` nach diesem Commit.
- Volle Testsuite, Web, Windows, macOS.

## PR-Text

`pr-text/44849.md` beschreibt `ff449be4a2`. Mit diesem Commit sind dort anzupassen: der Stand unter Validation, neun statt sechs Tests in `turning_point.rs`, und unter „What stays“ der Satz „A distance a little longer now puts the point exactly beside the foot, on the side it was on.“
