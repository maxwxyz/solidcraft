# Offene Prüfungen für 40309 und 40310

Diese Prüfungen laufen in der Cloud-Sitzung nicht, weil 15 GB Speicher und der freie Plattenplatz nicht reichen. Keine davon ist bisher auf diesen Ständen gelaufen.

| PR | Branch | SHA |
|---|---|---|
| 40309 | `claude/mass-principal-axes` | `cca53213bf` |
| 40310 | `claude/mass-datum-buttons` | `0088da85fa` |

40310 enthält 40309 vollständig. Wenn die Zeit knapp ist, zuerst 40310 prüfen. Für 40309 allein genügt dann Befehl 1.

Vor jedem Lauf den Stand holen (Adresse des Forks, der Branch ist dort öffentlich):

```bash
git fetch https://github.com/maxwxyz/solidcraft claude/mass-principal-axes claude/mass-datum-buttons
```

```bash
git checkout --detach 0088da85fa
```

Für 40309 dieselbe Zeile mit `cca53213bf`. Alle Befehle laufen im Wurzelordner des Repos.

## 1. Clippy, wie in der CI

Einzeln je Crate, damit nie zwei große Übersetzungen zugleich im Speicher liegen. `--jobs 2` ist für 16 GB gedacht. Hier brauchte schon `cargo check` der Engine mit Testcode zeitweise 13 GB.

```bash
cargo clippy -p solidcraft-doc --all-targets --profile ci --locked --jobs 2 -- -D warnings
```

```bash
cargo clippy -p solidcraft-engine --all-targets --profile ci --locked --jobs 2 -- -D warnings
```

```bash
cargo clippy -p solidcraft-ui-egui --all-targets --profile ci --locked --jobs 2 -- -D warnings
```

## 2. Browser-Build

```bash
cargo xtask wasm
```

## 3. Abdeckung der Kernel-Fälle

```bash
cargo xtask kernel-cases --coverage
```

## 4. Volle Testsätze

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
