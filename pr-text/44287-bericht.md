# PR 44287 (Issue 44183): acht Hinweise des Bots

Commit `f3e1d6360845084e0d0148a2f100d5c5ffe00b8e`, ein Commit direkt auf `72ab94d2e087a16904b440c1ac3c7a5c74e8a2b8`. Er liegt nur auf dem Sitzungszweig `claude/serene-brahmagupta-3542pt` (als Merge-Elternteil von `0d8f1fa1a7`). Der Kopf von `claude/motion-joint-settings-report` war beim letzten Abruf unverändert `72ab94d2e0`.

Er ersetzt den früheren Stand `fe22e12f63`. Bitte nur diesen übernehmen.

Alle acht Hinweise treffen zu und sind behoben.

1. **5095114739, Pflicht.** Die Grenzen eines zylindrischen Gelenks stehen jetzt als `written` mit `limit:rotZ:physics:low/high` an Stelle 0 und `limit:transZ:physics:low/high` an Stelle 1 im Bericht, der Export warnt nicht mehr, sie fehlten, und im Lauf heißen sie `export_only`.
2. **5095114765, Pflicht.** Der Export meldet je Gelenk, ob er seine Kopplung als Mimic oder Kopplungsgelenk geschrieben hat, und nur dann steht `motion_link` unter den Eingängen.
3. **5095114776, Pflicht.** Die Einstellungen eines unterdrückten Gelenks sind im Lauf `not_used`.
4. **5095114758, Pflicht.** Was ein geschriebenes starres Gelenk an ein geerdetes Teil bindet, gilt als fest, mit `floating_base` oder bei unterdrücktem Gelenk nicht. Dasselbe gilt für starre Gruppen, die der Export als starre Gelenke schreibt.
5. **5095114751.** Die Einheitsachsen haben eine feste Toleranz von 1e-5, nur die des Ursprungs wächst mit dem Abstand.
6. **5095114774.** Die feste Seite folgt aus den gelesenen Teilenamen, und wenn sie sich daraus nicht ergibt, fehlt `positive`.
7. **5095114746.** Genaue Namen werden vor nummerierten zugeordnet, bei gleichen Namen entscheiden zuerst die Teile.
8. **5095114784.** Der Test vergleicht an allen Stellen die ganze Liste der acht Attribute.

Dazu ein Fehler, den der PR selbst mitbringt und kein Hinweis nennt: `the_api_names_no_cadmpeg_type_outside_staged` schlug auf `72ab94d2e0` fehl, weil `crates/cadmpeg/src/lib.rs` die Gelenktypen mit `pub use` weiterreicht. Der Test verlangt, dass alles Öffentliche in `lib.rs` definiert ist. Die fünf Typen stehen jetzt dort, und drei Funktionen rufen das Modul auf. Am Verhalten ändert das nichts.

## Tests je Hinweis

| Hinweis | Test |
| --- | --- |
| 1 | `a_cylindrical_joints_two_ranges_are_in_the_file`, `settings_nothing_takes_are_named_one_by_one` (Lauf) |
| 2 | `a_screw_with_an_unlimited_driver_is_a_rack_and_pinion_joint` (geschrieben und ausgelassen) |
| 3 | `settings_nothing_takes_are_named_one_by_one` |
| 4 | `a_part_held_to_a_grounded_one_stays_put_in_the_file` |
| 5 | `a_turned_axis_far_from_the_origin_is_another_one` |
| 6, 8 | `a_changed_physics_file_names_each_missing_and_different_value` |
| 7 | `a_prim_is_the_joint_of_its_own_name_before_a_numbered_one` |

## Gelaufen, auf dem Endstand

- `solidcraft-engine`: 432 Tests bestanden, 1 von Haus aus ausgelassen. Enthalten sind die Tests von OpenUSD, Bewegungssimulation, Gelenken, Kopplungen, Befehlsschemas und `hostile_params_never_panic`.
- `solidcraft-cadmpeg`: alle 99 Tests der Bibliothek bestanden.
- Clippy mit `-D warnings` für `solidcraft-cadmpeg`, `solidcraft-io` und `solidcraft-engine`: ohne Befund.
- `rustfmt --check` auf den geänderten Dateien: ohne Befund.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`: bestanden.

## Nicht gelaufen

- Die ganze Testsammlung der Engine. Sie braucht mehr Speicher, als die Maschine hat; gebaut wurde mit den oben genannten Testdateien.
- Clippy für den Testcode, aus demselben Grund.
- Ein eigener Test für die weggelassene Kurvenkopplung. Sie läuft über denselben Weg wie die geprüfte Schraube.
