# Stand der Toleranzkette

Alle neuen Köpfe sind über diesen Zweig per SHA erreichbar. Jeder ist ein Fast-Forward des alten Kopfs und enthält main
`5241b501ba87f5d224bb547ca0d450d45191a71b` und `solidcraft-feature-tolerance` 0.74.0 in `Cargo.lock`.

| PR | Zweig | Alter Kopf | Neuer Kopf | Gelaufen | Fehlt noch |
|---|---|---|---|---|---|
| #40280 | `claude/tolerance-move-calculation` | `04b780937c1215f385cd6fea19f7da928a395310` | `b0743ba4251f79293423c141f4dac6fe883dec54` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine | nichts |
| #40281 | `claude/tolerance-study-evaluate` | `fb558ac848b98f7c7e6c40850802640b44e7c7cd` | `44fad83972f9f483e418eefdb63a75aa23117973` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine | nichts |
| #40292 | `claude/tolerance-solve-value` | `a6917cb166db1b7ea7b148ba1e21655803736797` | `d77c17a624d7373195e14d1e47ff5c126d0bfd47` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine | nichts |
| #40295 | `claude/tolerance-process-kinds` | `1e826c6595dc90db1295de1b6bb0b13bd594b149` | `ccbd6536d186764ea44a91f2c6f00bf7fd0d587a` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine | nichts |
| #40296 | `claude/tolerance-simulation` | `858bad1664f1b0ceed96d0fd611664ca40ab1e08` | `51f235ccbd7987d0a4b02c1a896067e2bbeb15d8` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine | nichts |
| #40297 | `claude/tolerance-spatial-chains` | `72f394ad043ccfa60776ed5458b546a2db5a35f4` | `723270c1212b286c1ca6ec13d288431511fffc01` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine | nichts |
| #40359 | `claude/tolerance-temperature` | `8439cd2995a6b3f539e2396e2cb4a05771016192` | `da721d0f369dc79d7d882386f144e18de2e2d038` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine | nichts |
| #40360 | `claude/tolerance-shared-effects` | `c590dd2d002478457eb11e9121126b30c5264d7e` | `de020448655de32f00d2e961596f34211a5e0153` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine | nichts |
| #40361 | `claude/tolerance-drift` | `ef01e20165292ce665f07cb00c8a51a85fae723b` | `8cb71d52a4e3cb0a61b4f38bd610f4211f87ef42` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine, cad-geom 755 Tests (1 ausgenommen), Clippy cad-geom, feature-tolerance 69 Tests, Clippy feature-tolerance | nichts |
| #41536 | `claude/tolerance-limits-from-drawing` | `6bc6d58b1d4049047b01f030956742ca1597fb64` | `5b06c85aa25e30204387701f176b5cf75dfddd5a` | Inhalt verglichen, Format, `cargo check` für feature-tolerance und engine, cad-geom 755 Tests (1 ausgenommen), Clippy cad-geom, feature-tolerance 69 Tests, Clippy feature-tolerance, Engine-Integration mit Filter `tolerance` 76 Tests | nichts |

## Was worin steckt

- #40281 bekam #40280, #40292, #40295 und #40297 bekamen #40281, #40296 bekam #40295, #40360 bekam #40296, #40361 bekam #40360, #41536 bekam #40361.
- #40359 bekam nur #40280. Dem Zweig fehlt heute der Commit `602d1721e1` aus #40281 (Überlauf wird abgelehnt), und er hätte in `docs/tolerance-studies.md` einen Konflikt. Er ist deshalb nicht hineingeholt.
- Durch #40281 kam in #40292, #40295 und #40297 und alles darüber eine Zeile dazu: die Quellenangabe für `tolerance-study-evaluate.json`, eine Datei, die diese Zweige schon hatten.

## Korrekturen

| PR | Commit | Inhalt |
|---|---|---|
| #40295 | `ccbd6536d186764ea44a91f2c6f00bf7fd0d587a` | `spread_sum` prüft auch die beiden Mittelwerte |
| #40296 | `51f235ccbd7987d0a4b02c1a896067e2bbeb15d8` | `failure_limits` prüft den Bereich zuerst, Abbruch auch beim Auswerten |
| #40361 | `8cb71d52a4e3cb0a61b4f38bd610f4211f87ef42` | Planungsbreite nahe 1e308 |

Sie sind gleich `6f1e763069`, `136732997f` und `b56a25546b`, nur auf dem jeweiligen Zweig neu angelegt.

## Prüfungen

Abgeschlossen: 10 von 10 Köpfen. Die Kette ist fertig geprüft und kann auf die PR-Zweige.

- Die 76 Engine-Tests auf #41536 liefen in `--test integration`, 61 davon in den Dateien der Toleranzbefehle. Gebaut mit `opt-level = 0`.
- Nicht gelaufen: volle Testreihen, Clippy der Engine, xtask-Prüfungen auf den neuen Köpfen, Tests auf den acht übrigen Köpfen.

## #40357 und #40358

| PR | Geprüfter Kopf | Neuer Kopf | Inhalt |
|---|---|---|---|
| #40357 | `adea151b40a6c2962ce658c3ca5aecfe45a2f216` | `782230271aa6594dcd0178c0af367622c0b62383` | eine Korrektur in `newer.rs` mit Test |
| #40358 | `2d4945e6068430d74d5f04b80fd48eea1ce7a7d5` | `64d098b5b60a88e95d66075f1fef9687651d8439` | Merge von #40357 |

Merge in `newer.rs` gelesen: Die Reihenfolge stimmt (Nummer, Text-Id oder Name, dann Kurve, sonst Platz). Eine Lücke im Ersatzweg:
Fällt die Text-Id beim Lesen weg, ging es vom Namen direkt zum Platz, ohne die Kurve. Korrigiert.

Gelaufen auf #40358: fertig. Format und `solidcraft-format` mit Filter `newer`: 17 Tests bestanden (Stand #40357, dieselbe Datei; ohne die Korrektur schlägt der neue Test fehl). Clippy ohne Meldung: format und doc mit `--all-targets`, engine mit `--lib --test "*"`. `solidcraft-doc` mit Filter `tolerance`: 74 Tests bestanden. `solidcraft-engine --test integration` mit Filter `tolerance`: 77 Tests bestanden, 62 davon in den Dateien der Toleranzbefehle. Nicht gelaufen: die Bibliotheks-Testfassung der Engine (Clippy und Tests), sie passt nicht in 16 GB; keiner ihrer Tests gehört zu den Toleranzstudien.

