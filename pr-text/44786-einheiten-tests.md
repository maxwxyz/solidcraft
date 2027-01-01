# PR 44786 (Hole Stacks): Prüfung der Einheiten und Stapelköpfe

Geprüft: `c203a9d287cc97bad822b93c5bcb7a21344eed9a`, direkt auf dem PR-Kopf `39b72615b1dd2002aec10756b920deead920b1a8`.
Testcommit: `90fa34f1776975e9c741ee885e1dab93ca271058`, direkt auf `c203a9d287`. Er ändert nur Tests.

**Urteil: kann gepusht werden, aber nur zusammen mit dem Testcommit.** Ohne ihn ist ein Test rot.

## Gescheitert und behoben

`hole_stacks::report::tests::bore_stack_uses_design_lengths_without_rounding_the_check` ist auf `c203a9d287` rot: Er erwartet `⌀0.3150 in`, das Fenster zeigt `⌀0.315 in`.

- Die Anzeige ist richtig, die Erwartung war falsch. `length_precision` zeigt Zoll überall in der App mit drei Stellen und nimmt die vierte nur, wenn sie nicht null ist. 8 mm sind 0,31496 in, auf vier Stellen 0.3150.
- Gegenprobe auf `39b72615b1`: Den Test gibt es dort noch nicht, er ist neu in `c203a9d287`. Die Formatierung (`display_units.rs`, `prefs.rs`) ist in beiden Ständen gleich. Ein Lauf auf `39b72615b1` war deshalb nicht nötig und fand nicht statt.
- Der Testcommit berichtigt die Erwartung. Am Programm ist nichts geändert.

## Abdeckung

| Fall | Test |
|---|---|
| mm und Zoll | vorhanden für die Zeilen, neu im Fenster |
| leere Felder: umgerechneter Hinweis, intern genau 0,1 und 0,05 mm | vorhanden für Werte und Zoll-Hinweis, neu im Fenster für beide Einheiten |
| Eingabe in Zoll kommt in mm an | vorhanden für die Parameter, neu im Fenster: 0.35 bis 0.5 in findet nur die Bohrung mit 10 mm |
| ein Kopf je Stapel | neu im Fenster |
| Lagen anklickbar | neu im Fenster: Kopf und jede Lage heben den Stapel hervor, ein zweiter Klick nimmt es zurück |

Neuer Test: `bore_table_reads_and_takes_lengths_in_the_design_unit` in `measurement_ui_tests.rs`.

Gemessen in Zoll: Grip 0.7874, ⌀0.3937 und ⌀0.315, Depth 0.3937, Achstoleranz 0.0039, Lagenspalt 0.0020.

**Auswahl:** Jede Lage hat eine eigene, anklickbare Zeile. Ein Klick hebt aber immer den ganzen Stapel hervor, nicht die einzelne Lage. Das war auf `39b72615b1` schon so, und der Hinweistext im Fenster sagt es auch („Select a row to highlight the hole or stack in the model").

## Läufe

Linux, Profil `ci` ohne debug-assertions, `--features solidcraft-io/trust-unknown-source`.

- Auf `c203a9d287` mit der ersten Fassung des neuen Tests: 274 bestanden, 2 gescheitert. Beide scheiterten an `0.3150`, der zweite war der neue Test mit derselben Vorgabe.
- Mit dem Testcommit: 309 bestanden, 0 gescheitert. Enthalten sind `hole_stacks::`, `bore_table_`, alle `measurement_ui_tests`, `message_id_lists_hold_only_message_ids` und die Tests zu Katalogen und Sprachen.
- `cargo clippy --all-targets -p solidcraft-ui-egui -- -D warnings`: sauber.
- `cargo xtask` mit `fmt --check`, `lists`, `ui-containers` und `i18n --check`: bestanden.
- Nicht gelaufen: die übrigen Tests von `solidcraft-ui-egui`, wasm, macOS und Windows.

## Diff gelesen

Im Fenster steht nichts mehr fest in mm. Beschriftungen, Felder, Hinweise und Werte nehmen die Einheit des Designs, und in keiner der acht Sprachen steht noch „mm" in den Texten. In mm bleiben nur die internen Vorgaben `AXIS_MM` und `GAP_MM` und die Felder des Befehls. Die Hinweise sind gerundet, die Prüfung rechnet mit den genauen Werten.
