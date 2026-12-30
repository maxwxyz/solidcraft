# Bericht: Clippy `large_enum_variant` bei 41533 und 41532

| PR | Zweig | Kopf | Commit |
| --- | --- | --- | --- |
| 41533 | `claude/hole-size-arrows` | `dd22c7a30eb3a7f9cee4ee17e8d23074b01c67a1` | `2e12ab6f8c9e673a4b4d46dbc8031ee42d5dd5c6` |
| 41532 | `claude/shell-dome-size-arrows` | `dce95a843632171af71c1396cf83478e316f192a` | `5d5ef7b51df46fd4a7dd00a0893e380e569c4aaf` |

Beide Köpfe wurden am 30.12.2026 frisch geholt und stimmten. Eine Korrektur von bherbruck war noch nicht dabei. Die Commits liegen in der Geschichte von `claude/charming-meitner-h28kun`, nicht auf den PR-Zweigen.

## Änderung

- `HoleOpts::recess_drafts` ist jetzt `Box<crate::dialogs_hole::RecessDrafts>` (`crates/ui-egui/src/dialogs.rs`). Der Default bleibt gleich, kein `allow`.
- `crates/ui-egui/src/hole_presets.rs` setzt den Inhalt der Box zurück (`*opts.recess_drafts = Default::default()`). Ohne diese zweite Zeile meldet Clippy `replace_box`.
- Der Inhalt ist in beiden Commits gleich.

## Geprüft

- `cargo clippy -p solidcraft-ui-egui --all-targets -- -D warnings` auf dem Commit für 41533: keine Meldung.
- Dasselbe, testweise mit `main` von tangency-labs zusammengeführt (`f7762d8760f9becb281f93ece3e696ebb798c584`, 30.12.2026 04:46 UTC): keine Meldung. Die Zusammenführung lief ohne Konflikt und ist nicht gepusht.
- `rustfmt --check` für die beiden geänderten Dateien: sauber.

## Nicht geprüft

- 41532 wurde nicht eigens gebaut. Die geänderte Stelle ist in beiden Ständen gleich, und 41532 lässt sich ebenfalls ohne Konflikt mit demselben `main` zusammenführen.
- Tests liefen dafür nicht. Am Verhalten ändert sich nichts, nur am Speicherort des Feldes.
