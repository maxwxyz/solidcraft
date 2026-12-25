# Offen zu PR 40297

Stand: `3756d9acff3eace1bf4ecc8b43bc057d6f830beb`, Branch `claude/tolerance-spatial-chains`.

## Bitte auf dem Mac laufen lassen

Das Test-Binary der Engine-Bibliothek passt hier nicht in 15 GB Speicher:

```
git checkout 3756d9acff
cargo test --profile ci -p solidcraft-engine --lib -- hostile_params_never_panic
```

Clippy für die Engine lief zuletzt auf `3393fb7cc9`, also vor den Korrekturen danach:

```
cargo clippy -p solidcraft-engine --lib --test integration -- -D warnings
```

Der Integrationslauf (`--test integration -- tolerance_ schema`) ist hier auf diesem Stand gelaufen: 891 von 891.

## Für PR 40178 (`placement_chain.rs`), dort nichts geändert

Jede schräge Drehung weitet die mitgeführte Box um bis zu √2. `limited_chain` misst das jetzt und lehnt
ab, was auf weniger als 1e-6 mm bekannt ist. Bei 45° je Gelenk ist das zwischen 40 und 48 Armen der Fall, bei
15° zwischen 64 und 128.

Längere Ketten gingen nur mit einer Änderung in `Chain::read`: aufeinanderfolgende Drehungen um dieselbe
Achse als Winkelsumme führen und Sinus und Kosinus je Arm einmal bilden. Das hilft nur ebenen Ketten.
Vorschlag für später, für 40297 nicht nötig.
