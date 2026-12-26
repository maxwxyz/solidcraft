# Offene Punkte für 40308, 40309 und 40310

| PR | Branch | geprüft bei | Kopf nach dem Merge von `main` (`e0f9009c2c`) |
|---|---|---|---|
| 40308 | `claude/mass-center-point` | `bd3d22ad22` | `0bb99b99a8` |
| 40309 | `claude/mass-principal-axes` | `09aff9e0da` | `d5e727189c` |
| 40310 | `claude/mass-datum-buttons` | `e318763047` | `727f77a457` |

Alle Prüfungen unten liefen vor dem Merge von `main`. Der eine Konflikt (`dialogs_auto.rs`) ist richtig aufgelöst, das habe ich gelesen, aber nicht gebaut.

40310 enthält die beiden anderen vollständig. Wenn die Zeit knapp ist, dort prüfen.

## Clippy: gelaufen, eine Lücke

Mit `-D warnings`, Profil `ci`, am Stand von 40310 (`c9f6efc7f9`), nach einer Korrektur an `e318763047` für `solidcraft-ui-egui` noch einmal:

- `cad-geom`, `solidcraft-geom`, `solidcraft-look`, `solidcraft-doc`: alle Ziele, ohne Meldung. `cad-geom` lief an `bd3d22ad22` und `09aff9e0da`.
- `solidcraft-engine`, `solidcraft-ui-egui`: Bibliothek und Integrationstests, ohne Meldung.
- Die Bibliothekstests dieser zwei Crates passen für Clippy nicht in 15 GB. Sie liefen in einem Auszug: 764 Tests der Engine und 567 der Oberfläche, darin alle Tests, die diese drei PRs hinzufügen oder ändern. Eine Meldung in `dialogs_auto_tests.rs`, behoben in `bd3d22ad22`.

Offen ist also nur Clippy über die übrigen Bibliothekstests, an denen die drei PRs nichts ändern. Das macht die CI.

## Bekannte Lücke: verlinktes Teil bewegt sich, während der Entwurf geschlossen ist

Ein Entwurf ist ohne die Körper seiner Links gespeichert. In der verlinkten Datei wird ein Teil in eine andere Komponente verschoben, während der Entwurf geschlossen ist. Beim Öffnen schlägt der Punkt am Schwerpunkt dann fehl und nennt den Grund, und seine Körper müssen neu gewählt werden. Im Test wandert er nicht zu einem anderen Körper.

`closed-design.patch` auf diesem Branch enthält einen Test, der das zeigt. Er lief am Stand `0088da85fa` und schlug für eine verlinkte `unit.sc` fehl: `doc.open` meldet zwei Fehler statt keinem. Der Fall mit einer STEP-Datei wurde nicht erreicht. Ursache: Der Abgleich des Links läuft beim Öffnen, bevor es ein Modell gibt (`tree::sync_doc_before_eval` in `component_link.rs`), und kann die Namen der gewogenen Körper deshalb nicht mitführen.

Vorschlag: ein eigener kleiner PR, sobald 40308 gemergt ist. Der Fall ist selten, der Schritt sagt, was fehlt, und die Änderung greift in das Öffnen verlinkter Entwürfe ein.

## Nicht gelaufen: Browser-Build

```bash
cargo xtask wasm
```

## Nicht gelaufen: Abdeckung der Kernel-Fälle

```bash
cargo xtask kernel-cases --coverage
```

## Nicht gelaufen: volle Testsätze

Der größte Posten. Ob das Binden der vollen Testprogramme in 16 GB passt, habe ich nicht gemessen; hier ging es nicht.

```bash
RUST_MIN_STACK=8388608 cargo nextest run -p solidcraft-doc --lib --bins --tests --cargo-profile ci --locked --build-jobs 2 --profile ci
```

```bash
RUST_MIN_STACK=8388608 cargo nextest run -p solidcraft-engine --lib --bins --tests --cargo-profile ci --locked --build-jobs 2 --profile ci
```

```bash
RUST_MIN_STACK=8388608 cargo nextest run -p solidcraft-ui-egui --lib --bins --tests --cargo-profile ci --locked --build-jobs 2 --profile ci
```
