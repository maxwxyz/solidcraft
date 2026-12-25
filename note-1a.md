# Paket 1a (36586): Stand

Kein Hindernis. Beide Branches sind gepusht und können als Basis dienen. Code ändert sich nur noch, falls ein Test etwas findet.

| Branch | Commit |
|---|---|
| `claude/tolerance-move-calculation` | `5c4aaba5cb`, enthält `claude/tolerance-spread-maths` bis `c161dcd0f2` |
| `claude/tolerance-study-evaluate` | `cbb357cc2f`, enthält den Stand darüber |

## Gebaut und getestet

| Was | Commit | Ergebnis |
|---|---|---|
| `cargo test --profile ci -p solidcraft-engine --test integration -- tolerance_stack` | `7d454114cf` | 26 bestanden |
| Bytevergleich von `inspect.tolerance_stack` gegen `main`, 301 Anfragen, 56 davon abgelehnt | `7d454114cf` | 301 gleich |
| `cargo test --profile ci -p solidcraft-engine --test integration -- tolerance_ schema::coverage` | `37cce88708` | 58 bestanden, 11 davon zu `tolerance.study.evaluate` |
| dieselbe Testdatei, Filter `unit::schema::` | `37cce88708` | 841 bestanden |
| `cargo test -p cad-geom --lib` | `cbb357cc2f` | 660 bestanden, 1 übersprungen |

Der Vergleich für "vorher" lief mit der Datei `tolerance_stack.rs` von `main` im sonst gleichen Baum.

## Noch nicht gelaufen

- Engine-Tests und Bytevergleich nach dem Zusammenlegen von Streuungsformel und Zufallsgenerator (`5c4aaba5cb`). Der Bau läuft mit `-j1` und dauert über eine Stunde.
- Danach dasselbe für `claude/tolerance-study-evaluate`.
- Clippy für die Engine und `hostile_params_never_panic` über alle Befehle.
- Die PR-Texte folgen mit den Ergebnissen.

## Was sich für die anderen Pakete geändert hat

- **JSON von `tolerance.study.evaluate`** folgt dem Konzept: `definition` mit `variables` (`id`, `name`, `nominal.expression`, `limits`: `deviations`, `sizes` oder `"exact"`) und `measures` (`id`, `equation.linear` mit `factor`, `equation.constant`, `requirement` mit `lower`, `upper`, `target`). Die Form mit `closing_dimensions`, `coefficient`, `tolerance`, `plus` und `minus` gibt es nicht mehr.
- **Rust-Kern:** Die Typnamen sind geblieben. `Linear` hat zusätzlich `constant`. `Requirement::checks` liefert Abstand und Status je Grenze. `row(index, name)` und `measure(index, name)` ersetzen `row(list, index, name)`.
- **Meldungen:** ``row 2 `Insert`: ...`` und ``measure `Gap`, row 2: ...``, gezählt ab 1.
- **`cad_geom`:** `scatter::Distribution` ist weg, es gilt `process_spread::ProcessKind`. `linear_range` nimmt als erstes Argument die feste Länge.
- **Nicht enthalten:** der 3σ-Bereich und der erwartete Anteil außerhalb. Beides steckt in `claude/tolerance-process-kinds`.
