# PR 44417 (#40780): sieben Bot-Hinweise

Gebaut hat 40780 diese Sitzung. Grundlage ist der Kopf `21326b509741ba98347d68eebb3ee5fcb109b81f`.

Commit: `137b56052b99adff3010e5cbe4ebe04712e94d15`, ein Commit darauf, main nicht gemergt. Er liegt nur auf dem Sitzungszweig `claude/charming-heisenberg-6ulbua`, der PR-Zweig `claude/weld-limits-choice` ist unverändert.

## Die Hinweise

1. **5095708280, Stirnnaht: trifft zu, behoben.** Der Hinweis zum Versatz trägt jetzt neben dem Etikett für Stufe D (`outside`) ein eigenes Urteil zur Stufe der Naht (`limit`). 0,8 mm an 3-mm-Blechen sind bei ISO 5817 C (0,65 mm) nun außerhalb. Geurteilt wird nach der Grenze der Norm, ein eigenes stilles Band bestimmt nur noch, ab wann der Versatz gemeldet wird.
2. **5095708284, schneller Weg für gerade Kehlnähte: trifft zu, behoben.** Er meldet Schenkel, Kehle und Wölbung jetzt mit denselben Funktionen wie der allgemeine Weg. Ein Vergleichstest baut sieben Fälle auf zwei Teilen und an der Innenecke eines Teils und verlangt auf beiden Wegen dieselben Meldungen.
3. **5095708288, `ISO 10042-B` mit `iso5817`: trifft zu, behoben.** Der Plattenversatz wird dann nach ISO 10042 B beurteilt, 1,6 mm bei 8 mm, und `judged_by()` nennt „ISO 10042 B“. Mit `from_symbols` bleibt es bei ISO 5817 B.
4. **5095708294, Wurzelöffnung: trifft zu, behoben.** Die Hinweise von Stumpfnähten tragen ein eigenes Feld `past_limit` statt eines Vergleichs mit dem Text. Die Wurzelöffnung über 16 mm zählt damit in `out_of_tolerance` und `why`. Ohne Grenzen wird sie weiter nur gemeldet, die Naht baut in jedem Fall.
5. **5095708277, andere Seite: trifft zu, behoben.** Der Filter vergleicht beide Seiten. Die Antwort nennt bei einer eigenen Naht auf der anderen Seite zusätzlich `other_side_limits`, sonst stünde dort nur die unveränderte Norm der Hauptseite.
6. **5095708299, Doku: trifft zu, ergänzt.** `docs/weld-tool.md` sagt jetzt, dass Stumpfnähte bei `from_symbols` unter AWS-Symbolen und bei einer Güte nach ISO 10042 bei ISO 5817 B bleiben und die Wahl `aws_d1_1` oder `iso5817` das Urteil deshalb ändern kann.
7. **5095708273, Attribution-Zeile: trifft nicht zu, nichts geändert.** `needs_attribution` in `xtask/src/assets.rs` nimmt `assets/locales/pending/` ausdrücklich aus, und `cargo xtask assets` läuft ohne Befund durch.

## Zusätzlich

- Derselbe Fehler wie in Punkt 1 steckte im Spalt einer Kehlnaht zwischen zwei Teilen: Ein eigenes stilles Band, das enger ist als die Norm, ließ die Naht als außerhalb gelten. Auch dort entscheidet jetzt die Norm (`past_limit`), mit Test.
- Ein eigenes stilles Band, das weiter ist als die Norm, unterdrückt den Hinweis wie bisher ganz. Dann gibt es auch kein Urteil „außerhalb“. Das ist unverändert.
- Für die nicht gefüllte Decklage einer Stumpfnaht kennt der Code keine Grenze nach ISO 10042. Mit gewählten Grenzen und Aluminiumgüte wird die Mulde gemeldet, aber nicht als Überschreitung, und der Text sagt das.

## Was lief

Endstand in einem eigenen Bauordner, danach nur noch zwei Dateien mit rustfmt umbrochen.

- `solidcraft-feature-weld`, alle Tests: 833 bestanden, 0 Fehler, 5 als ignoriert markiert.
- Engine, alle Tests mit `weld`, `script` oder zu den Schemas: 249 bestanden, 0 Fehler, 1 als ignoriert markiert. Die übrigen Testdateien der Engine waren für den Bau ausgelagert, weil der Speicher für alle nicht reicht.
- Clippy mit `-D warnings` für `solidcraft-feature-weld`, `solidcraft-doc` und `solidcraft-engine`: ohne Befund. Mit Tests für `solidcraft-feature-weld` und `solidcraft-engine`: ohne Befund, dabei waren wegen der ausgelagerten Dateien die Regeln zu unbenutztem Code aus.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `assets`, dazu rustfmt und `git diff --check`: ohne Befund.
- Der Vergleich mit 0.77.0 an drei Entwürfen aus der Beschreibung wurde nicht wiederholt.
- Punkt 5 ließ sich mit dem Stand vor dieser Änderung nachstellen: Die Naht fehlte in der Antwort.

Nicht gelaufen: die ganze Engine-Suite, die Fenstertests (am Fenster wurde nichts geändert) und der wasm-Bau.

„Test change:“ ist nicht nötig. Kein vorhandener Test bekam einen anderen erwarteten Wert. Geändert sind nur Konstruktoren, die ein neues Feld haben, und Muster, die es überlesen.

## Überholte Sätze der Beschreibung

- „A design without the field gives the same notices …“ stimmt nicht mehr ganz. Neu gemeldet werden auch unter ISO eine gerade Kehlnaht mit zu kleiner Kehle oder zu starker Wölbung (Punkt 2) und eine Stirnnaht, deren Versatz die Grenze ihrer eigenen Stufe überschreitet (Punkt 1). Vorschlag: `A design without the field is judged by the same limits as before. Two notices are new there: a straight fillet now tells a throat or a convexity past its limit as every other fillet does, and an edge weld's step is judged by the weld's own level instead of level D.`
- Testzahlen: `solidcraft-feature-weld` 833 statt 830, die Engine-Zahl ersetzen durch `249 weld, script and schema tests of the engine`.
- Der Satz unter „Rationale“ zum Plattenversatz bei AWS gilt auch für Aluminium: `Where the symbols decide, a groove weld under AWS symbols and one with an ISO 10042 quality keep ISO 5817 B for the plate offset.`
- Bei `weld.standard` ergänzen: `For a weld whose other side is a weld of its own the reply also has other_side_limits.`
