# PR 44509 auf main 7b3fec5160: Bericht

Erreichbar über den Sitzungszweig `claude/bold-bohr-uqo4rm`, Reihenfolge der Commits:

1. `9f60abf50800e4035a700696a9128e19a13ab19e`: Merge von main `7b3fec51601caf3d957e150186ee2f4df70f72cc` in `325f7b3f1f96bd160f30d22086f497da955ca68a`, mit der Korrektur an der neuen Stelle.
2. `c931669e6dbcae85391a6f055d27a9b53c64c198`: Tests. Das ist der neue Kopf für den PR.

## Konflikt

Er lag nur in `crates/kernel-solidcore/src/boundary_network.rs`. Der Aufbau von main ist übernommen: `boundary_join` und `boundary_join_with` rufen beide `sewn_along_an_edge` auf. Dort steht jetzt `sewn_together` statt der Kantenzählung, damit haben beide Wege die Korrektur.

`sewn_together` liefert keine Antwort, wenn der genähte Körper keine `history()` hat oder sie nicht für jede Fläche sagt, aus welchem Körper sie stammt. Dann gilt die bisherige Kantenzählung. Die Meldung „doesn't tell which body its faces are from“ gibt es nicht mehr, ein guter Join scheitert daran also nicht.

Bleibt so: Ein Kernel ohne `history()` hat weiter den Fehler aus #44508 (Streifen am Ende einer längeren Kante wird abgelehnt).

## Tests

- **Streifen an der halben Quadratseite**, beide Reihenfolgen: 2 Flächen, Fläche 1 + 0,5 = 1,5, eine gemeinsame Kante mit Mitte (0,25, 0). Kanten von Hand: Die Quadratseite wird geteilt (5), eine Hälfte ist zugleich eine der 4 Streifenkanten, also 5 + 4 - 1 = 8, genauso viele wie vorher zusammen.
- **Bogen auf dem L**: 40·20 + 20·20 = 1200, dazu π·5·20 = 100π. 2 Flächen, eine gemeinsame Kante mit Mitte (30, 20, 0).
- **Naht ohne `history()`**: Zwei Quadrate mit einer ganzen gemeinsamen Seite werden verbunden (Fläche 2), zwei getrennte weiter abgelehnt.
- **Anderer Kernel** (`crates/kernel/src/unrouted.rs`, Loopback): ein Streifen von 25 an der halben Seite eines Quadrats von 100, Fläche 125, auf beiden Kerneln mit derselben Herkunft der Flächen.

Die Werte von brett19 stimmen mit der Rechnung von Hand überein und sind unverändert übernommen. Alle Tests bestanden beim ersten Lauf.

## Answers point by point (English)

brett19, [8223528422](https://github.com/tangency-labs/solidcraft/pull/44509#issuecomment-8223528422):

- **The count moved into `sewn_along_an_edge`**: `sewn_together` now replaces the count there, so bodies another kernel holds get the fix too (`operations_made_of_routed_ones_run_on_the_kernel_that_holds_the_bodies`, with a new strip on half of a sheet's side).
- **A stitch that reports no history**: the join goes back to the edge count and no longer fails for that reason (`a_stitch_without_history_still_joins`).
- **A strip on half of a square's side**: added in both orders with your values, which agree with a calculation by hand (`a_strip_on_half_of_a_squares_side_is_joined_in_either_order`).
- **An arch whose corner lands on another edge**: added with your values, which agree with a calculation by hand (`an_arch_with_a_corner_on_another_edge_is_joined`).

bherbruck, [8224397625](https://github.com/tangency-labs/solidcraft/pull/44509#issuecomment-8224397625):

- **Fall back to main's count when `joined.history()` is `None`**: done, for solidcore's own stitch and for another kernel's; the same applies where the history doesn't name the source of every face (`a_stitch_without_history_still_joins`).
- **The conflict with main**: main is merged and the test sits in `sewn_along_an_edge`, used by `boundary_join` and `boundary_join_with`.

## Gelaufen

Alles auf `c931669e6d`, Linux, Profil `ci`:

- `solidcraft-kernel-solidcore`, Filter `boundary`, `stitch`, `join`, `sewn`: 225 bestanden, 0 gescheitert, 2 ignoriert.
- `solidcraft-kernel` mit `backend-loopback`, Filter `boundary`, `stitch`, `join`, `routed`: 29 bestanden, 0 gescheitert, 0 ignoriert.
- `solidcraft-engine`, Filter `surface_boundary`: 41 bestanden, 0 gescheitert, 0 ignoriert, darunter die beiden Tests dieses PRs. Das volle Testprogramm der Engine passte nicht in den Speicher (Abbruch bei 12,4 GB). Deshalb waren für diesen Lauf 150 andere Testdateien der Engine vorübergehend ausgeblendet. Der geprüfte Code und die 41 Tests waren unverändert, die Ausblendung ist in keinem Commit.
- Clippy mit `-D warnings`, alle Ziele, für `solidcraft-kernel-solidcore` und `solidcraft-kernel`: ohne Befund.
- `cargo fmt` für die geänderten Dateien: ohne Befund.
- `cargo xtask layers`, `app-geometry`, `mesh-decisions`: bestanden.

## Nicht gelaufen

- Clippy für `solidcraft-engine`: Der PR ändert dort nur Tests, sie sind gegenüber `325f7b3f1f` unverändert.
- Die übrigen Tests von `solidcraft-engine`, das macht die CI.
- `cargo xtask ci` als Ganzes und der wasm-Build.
