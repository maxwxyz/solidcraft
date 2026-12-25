# Paket 1a (36586): Stand

Kein Hindernis. Beide Branches sind gepusht und können als Basis dienen. Code ändert sich nur noch, falls ein Test etwas findet.

| Branch | Commit |
|---|---|
| `claude/tolerance-move-calculation` | `5c4aaba5cb`, enthält `claude/tolerance-spread-maths` bis `c161dcd0f2` |
| `claude/tolerance-study-evaluate` | `89cf03b4c2`, enthält den Stand darüber |

## Gebaut und getestet

| Was | Commit | Ergebnis |
|---|---|---|
| `cargo test -j1 --profile ci -p solidcraft-engine --test integration -- tolerance_ schema` | `89cf03b4c2` | 882 bestanden, 10 davon zu `tolerance.study.evaluate` |
| `cargo test -j1 --profile ci -p solidcraft-engine --test integration -- tolerance_stack` | `5c4aaba5cb` | 26 bestanden |
| Bytevergleich von `inspect.tolerance_stack` gegen die Datei von `main`, 301 Anfragen, 56 davon abgelehnt | `7d454114cf` | 301 gleich |
| `cargo test -p cad-geom --lib` | `cbb357cc2f` | 660 bestanden, 1 übersprungen (Zeitmessung) |

Den Bytevergleich habe ich nach dem Zusammenlegen von Streuungsformel und Zufallsgenerator nicht wiederholt, weil ihr ihn selbst macht. Die festgeschriebenen Antworten, auf das letzte Bit verglichen, bestehen auf `5c4aaba5cb`.

## Behoben

`tolerance.study.evaluate` zählt seit `89cf03b4c2` als lesend und läuft auf einer Kopie. Der Befund stimmte.

## Hier nicht gelaufen, bitte in der CI ansehen

Der Bau dieser Tests braucht auch allein und mit `-j1` mehr als die 16 GB dieser Maschine und wurde vom System beendet. Es gibt also kein Ergebnis, weder gut noch schlecht:

- `copy_read_audit` in `solidcraft-ui-egui`, die Prüfung zu dem behobenen Befund
- `control_pending` und `hostile_params_never_panic` in den Unit-Tests der Engine

Clippy für die Engine lief nicht durch, der wasm-Bau lief nicht.

Alle Ergebnisse oben gelten für die genannten Commits, nicht für spätere auf denselben Branches.

## Dateien

- `pr-tolerance-move-calculation.md` für 40280, `pr-tolerance-study-evaluate.md` für 40281
- `example-tolerance-study-evaluate.md`: Anfrage und echte Antwort, eine von zwei Grenzen verletzt
- `before-inspect-tolerance-stack.json`: ganze Antwort auf das Beispiel aus 36583 mit dem Code von `main`. Mit `7d454114cf` ist sie Byte für Byte gleich.

## Was sich für die anderen Pakete geändert hat

- **JSON von `tolerance.study.evaluate`** folgt dem Konzept: `definition` mit `variables` (`id`, `name`, `nominal.expression`, `limits`: `deviations`, `sizes` oder `"exact"`) und `measures` (`id`, `equation.linear` mit `factor`, `equation.constant`, `requirement` mit `lower`, `upper`, `target`). Die Form mit `closing_dimensions`, `coefficient`, `tolerance`, `plus` und `minus` gibt es nicht mehr.
- **Rust-Kern:** Die Typnamen sind geblieben. `Linear` hat zusätzlich `constant`. `Requirement::checks` liefert Abstand und Status je Grenze. `row(index, name)` und `measure(index, name)` ersetzen `row(list, index, name)`.
- **Meldungen:** ``row 2 `Insert`: ...`` und ``measure `Gap`, row 2: ...``, gezählt ab 1.
- **`cad_geom`:** `scatter::Distribution` ist weg, es gilt `process_spread::ProcessKind`. `linear_range` nimmt als erstes Argument die feste Länge.
- **Nicht enthalten:** der 3σ-Bereich und der erwartete Anteil außerhalb. Beides steckt in `claude/tolerance-process-kinds`.
