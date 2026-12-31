# 44979: fünf Bot-Hinweise

Commit direkt auf `efee8d53f94ab303afb30535c75b65e00b218633`:

`d9632413d7eeaf0121b496bb29b301667884d06d`

Nichts auf den PR-Zweig gepusht. Alle fünf Hinweise treffen zu, dazu der sechste Punkt im Block 5102548094 (Winkel).

## Je Hinweis

- 5102548110: Fixed: when a STEP file holds components in two standards, every toleranced size now states in the file whether it limits the form, so an ASME size keeps its envelope requirement.
- 5102548076: Fixed: a size set to be independent of form no longer warns that a straightness or flatness tolerance can lift the envelope.
- 5102548087: Fixed: a straightness or flatness tolerance on the same feature is now found on every annotation plane, not only on the size's own.
- 5102548094: Fixed: `form` is now checked against the role set in the same command, and a refused command changes nothing.
- 5102548094, second finding: Fixed: a dimension named by its parameter is now checked like one named by its id, so an angle refuses `form` both ways.
- 5102548124: Fixed: the open question about another standard is asked again after the design changes, with the sizes as they are now, and closes when nothing would change.

## Was lief (auf diesem Commit)

- Clippy mit `-D warnings` und `--all-targets` für `solidcraft-engine` und `solidcraft-ui-egui`: ohne Befund.
- Engine-Tests mit den Filtern drawing_gdt, annotation, pmi, clipboard, dimension_tolerance, schema und hostile: 726 bestanden, 1 ignoriert.
- Tests der Oberfläche mit den Filtern model_gdt und annotation: 36 bestanden.
- `cargo fmt --all --check` und die xtask-Prüfungen lists, app-geometry, layers, mesh-decisions und ui-containers: bestanden. app-geometry warnt vor einer veralteten Zeile (`held_cylinder`), die nicht aus diesem Commit kommt.
- Gegenprobe: jede der sechs Korrekturen einzeln abgeschaltet, jedes Mal scheitert genau der zugehörige Test.

| Hinweis | Test |
|---|---|
| 5102548110 | `a_step_file_of_two_standards_says_at_each_size_whether_it_limits_the_form` (neu) |
| 5102548076, 5102548087, 5102548094 und der Winkel | `a_size_the_envelope_is_not_checked_for_says_so_and_what_is_no_size_is_refused` (erweitert) |
| 5102548124 | `another_standard_names_the_sizes_it_reads_another_way_before_the_switch` (erweitert) |

## Was nicht lief

- Kein vollständiges `cargo xtask ci`, kein wasm-Bau, keine neuen Bilder: an der Oberfläche ändert sich nur, wann die offene Frage neu gestellt wird.
