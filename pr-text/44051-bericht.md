# PR 44051 (#39271): Bericht zum Hinweis von bherbruck

- **Commit:** `f2bd9718c6000af50b33662f6abea961e7b6f83d`, ein Commit auf `f8cc9ad8752c68e37dc17c027201e31893d81fd0` (dem bisherigen Stand des PR-Zweigs).
- **Wo er liegt:** auf `claude/loving-hamilton-shpye4`, dort eingemischt. Der PR-Zweig `claude/component-pattern-holes` ist unverändert. Er lässt sich mit Fast-forward auf diesen Commit setzen.

## Was sich geändert hat

Der Hinweis ist berechtigt. `fingerprinted` in `crates/doc/src/eval_pattern_follow.rs` hat jedes Feature kopiert und erst danach geprüft, ob es ein folgendes Muster ist. Bei einem Import kopierte das bei jeder Auswertung alle Flächennamen mit.

Jetzt wird zuerst die Art des Features geprüft. Kopiert wird nur ein folgendes Muster. Der Text, aus dem der Fingerabdruck entsteht, ist derselbe.

Neuer Test in der vorhandenen Datei `crates/doc/tests/saved_model_decode.rs`: `evaluating_again_does_not_copy_an_unchanged_import`. Er zählt, was eine zweite, unveränderte Auswertung an Speicher anfordert. Mit 1 048 576 Byte Flächennamen an einem Import:

| | angefordert |
|---|---|
| alter Code | 1 053 119 Byte, der Test schlägt fehl |
| neuer Code | wächst nicht mehr mit den Flächennamen, der Test besteht |

## Was gelaufen ist (alles auf `f2bd9718c6`)

| Prüfung | Ergebnis |
|---|---|
| `solidcraft-doc --test saved_model_decode` | 2 bestanden, 1 ignoriert |
| `solidcraft-doc --lib`, vollständig, mit `eval::import_fingerprint_tests` | 3434 bestanden, 0 fehlgeschlagen, 41 ignoriert |
| `solidcraft-engine --lib`, Filter `follow patterns_tests` | 1224 bestanden, 0 fehlgeschlagen |
| Clippy `solidcraft-doc --all-targets -D warnings` | sauber |
| `cargo xtask lists`, `app-geometry`, `mesh-decisions`, `layers` | bestanden |

## Was nicht gelaufen ist

- `cargo xtask ci`, der Browser-Bau, Windows und macOS.
- Die vollständigen Testläufe von `solidcraft-engine` und `solidcraft-ui-egui`. Der Commit ändert in beiden nichts.

## Main ist nicht eingemischt

Der gewünschte Merge von `tangency-labs` main fehlt, aus zwei Gründen:

1. Max hat für diesen PR-Zweig vorgegeben, main nicht einzumischen. Das kann nur Max ändern.
2. Das Upstream-Repository ist in dieser Sitzung nicht freigegeben. Der `main` des Forks steht auf `bbf3c1b300863ce9010043b2bcf200705305d635`, und das ist schon die Basis des Zweigs.

Die Konflikte, die bherbruck nennt (`crates/engine/src/cmd/patterns_tests.rs`, `crates/ui-egui/src/tools.rs`), sind damit noch offen.
