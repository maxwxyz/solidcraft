# Offen

**40235, Kopf `89cb14d00a`: clippy schlägt fehl.** `crates/ui-egui/src/distance_map.rs`, Regel `clippy::some_filter` (Rust 1.99.1, `-D warnings`):

```rust
"fit" => Some((*range_mm)?).filter(|_| check == Some(false)),
```

Vorschlag von clippy, gleiche Bedeutung:

```rust
"fit" => (check == Some(false)).then_some((*range_mm)?),
```

Auf dem Zweig von 40421 steht es seit `62b67f7aae` so. Steht es in 40235 wortgleich, gibt es keinen Konflikt. An `claude/compare-deviation-colours` ist nichts geändert.

Prüfbefehl:

```bash
cargo clippy --profile ci -p solidcraft-ui-egui --all-targets -- -D warnings
```

**40421:** `89cb14d00a` ist als `62b67f7aae` gemergt und gepusht. Die abschließenden Tests laufen an diesem Stand, die Zahlen kommen in `pr-text/compare-curves.md`.
