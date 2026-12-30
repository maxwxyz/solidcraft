# Bericht zu PR 44055, app-geometry

**Commit: `0b81304099b317897e4bbd40f68f3e30669eab30`**, ein Commit direkt auf `091f2944ae6380649473317e9ea85a64fb7a14d5`. Der Kopf von `claude/sweep-trim-ends` war vor dem Commit frisch geholt und unverändert.

Der Commit ist über einen Merge auf `claude/youthful-gates-monrqr` erreichbar, der die Dateien dort nicht ändert. Einen Zweig `claude/sweep-trim-ends-check` habe ich nicht angelegt, weil diese Sitzung nur auf ihren Sitzungszweig pushen darf. Bitte nur den Commit übernehmen, nicht den Zweig.

## Ursache und Korrektur

`direction_offset` (`crates/kernel-solidcore/src/smlib_sweeps.rs`) hat die Richtung am Pfadanfang noch einmal normiert. Das war überflüssig: `PathSpan::tangents` (`solidcore/crates/cad-geom/src/path.rs:191`) liefert Einheitsvektoren, und beide Aufrufer nehmen die Richtung von dort. Die Normierung ist weg, sonst ändert sich nichts. `affine_turned` hätte nicht geholfen, es normiert die Achse nicht selbst. `xtask/app-geometry.txt` ist unverändert.

Die Prüfung hatte ich beim ersten Commit nicht laufen lassen.

## Geprüft auf diesem Stand

- `cargo xtask` `app-geometry`, `mesh-decisions`, `layers`, `lists`: bestanden. `app-geometry` warnt, dass die Zeile für `crates/smlib/src/core/sweep.rs:turned` veraltet ist; das betrifft eine Datei, die dieser PR nicht ändert.
- Format; Clippy mit `-D warnings` und `--all-targets` für `solidcraft-kernel-solidcore`: sauber.
- `solidcraft-kernel-solidcore`, Tests mit `sweep`: 124 bestanden.
- `solidcraft-engine`, Integrationstests mit `sweep_options`: 49 bestanden, darunter `a_sweep_kept_to_a_direction_starts_past_a_corner_as_the_whole_one_runs_there`.

Nicht gelaufen: volles `cargo xtask ci`, wasm, UI-Tests. An den Bildern im PR ändert sich nichts.
