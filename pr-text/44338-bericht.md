# PR 44338 (#44337): Bericht zu den 16 Hinweisen von CodeRabbit

- **Commit:** `819d16983405ce2461304219ef9e27437410ebb2`, ein Commit auf `275878638a891158320eca61472687460165d1a1`. Das ist die Einmischung von `f2bd9718c6000af50b33662f6abea961e7b6f83d` (44051) in den bisherigen Stand `be2426230a87331bc8ae1a005b41afca6a48774b`.
- **Wo er liegt:** auf `claude/loving-hamilton-shpye4`, dort eingemischt. Der Zweig `claude/follow-pattern-linked-and-path` ist unverändert und lässt sich mit Fast-forward auf diesen Commit setzen. `main` ist nicht eingemischt.
- **Ergebnis:** Alle 16 Hinweise waren berechtigt und sind behoben. Keiner wurde abgelehnt. Der frühere Commit `9f1528f36a` war der ungetestete Zwischenstand und ist ersetzt.

## Answers per finding

| # | Finding | Answer |
|---|---|---|
| 1 | 5096151801 | Fixed: a linked pattern now keeps a digest of the path of every link in between, and when a design in between is pointed at another file, a pattern with the same ids is taken for the same one only if it also has the same name; otherwise the follower names the cause and hides its copies. |
| 2 | 5096151823 | Fixed: the pattern remembers the middle and the axis of the copied opening and moves parts that no joint holds by the opening's own motion together with the motion of its part, once, also when several patterns share the part or a joint already took it along. |
| 3 | 5096151847 | Fixed: the Move record is kept in the saved model as soon as the design has any pattern of features, or a link that has patterns, before the Move, so a design that links it reads the holes where the Move took them. |
| 4 | 5096151855 | Fixed: Paste New no longer fails; the copy of a linked part is not linked, so its followers are pasted as separate placements where they stand, without the pattern, and the reply says so. |
| 5 | 5096151781 | Fixed: when the followed pattern is gone, copies made by a second pattern on top of it are hidden too. |
| 6 | 5096151795 | Fixed: a link now keeps the names of the hole faces of nested patterns, so a picked face is matched by name, and the nearest-axis search is removed. |
| 7 | 5096151818 | Fixed: the check of the order and of the history marker now runs before the linked branch returns. |
| 8 | 5096151829 | Fixed: middle, axis, distance and motion of an opening are computed by the new `HoleLine` in `solidcore/crates/cad-geom`, with its own tests. |
| 9 | 5096151833 | Fixed: further parts are checked against the real extent of the openings; a pin in each of two stacked plates counts as two holes, while a bolt through both still takes its washer and its nut along. |
| 10 | 5096151859 | Fixed: the help names linked patterns, Pattern on Path and `part`. |
| 11 | 5096151868 | Fixed: the holes must be copies of the same opening, by its feature and its key, not only of the same pattern. |
| 12 | 5096151874 | Fixed: Insert Part passes the opening and the placement of the picked hole on, so with stacked identical plates the screws follow the plate that was picked. |
| 13 | 5096151882 | Fixed: a point on the countersink is resolved with `follow_pattern` in the same way as without it. |
| 14 | 5096151888 | Fixed: the deferred warning is stored with the id of the joint and dropped when the joint exists again. |
| 15 | 5096151897 | Fixed: the test uses `base`, and checks that a pin stands in each hole. |
| 16 | 5096151906 | Fixed: when the name is not unique in its part, the window sends the full list of ids, which `solid.pattern.follow` accepts as `pattern`. |

## Tests

Alles lief auf `819d169834`, soweit nicht anders vermerkt.

| Prüfung | Ergebnis |
|---|---|
| `cad-geom` (im Workspace `solidcore/`), vollständig | 1075 bestanden, 0 fehlgeschlagen, 2 ignoriert |
| `solidcraft-doc`, vollständig | 3436 bestanden, 0 fehlgeschlagen, 42 ignoriert |
| `solidcraft-engine --lib`, Filter `follow patterns_tests component_clone parts link mirror_planes` | 2538 bestanden, 1 fehlgeschlagen, 9 ignoriert |
| `solidcraft-ui-egui --lib`, Filter `pattern follow dialogs` | 2383 bestanden, 0 fehlgeschlagen, 3 ignoriert |
| Clippy `--all-targets -D warnings` für `cad-geom`, `solidcraft-doc`, `solidcraft-engine`, `solidcraft-ui-egui` | sauber |
| `cargo xtask lists`, `app-geometry`, `mesh-decisions`, `layers`, `skills`, `ui-containers`, `scripts/test-format-pending.sh` | bestanden |

Der eine Fehlschlag ist `a_failed_save_keeps_a_drawing_files_link_and_what_it_cannot_read`. Der Test macht einen Ordner schreibgeschützt und erwartet, dass Speichern scheitert. Der Container läuft als root, für den der Schutz nicht gilt. Mit dieser Änderung hat er nichts zu tun.

**Gegenprobe** (die neuen Engine-Tests mit dem Code von `275878638a`, Filter `patterns_tests component_clone`): 687 bestanden, 13 fehlgeschlagen. Alle 13 gehören zu den Hinweisen und bestehen auf `819d169834`:

- `a_copied_subassembly_with_a_linked_plate_keeps_the_places_of_its_pins`
- `a_joint_that_undo_brought_back_is_not_reported`
- `a_linked_pattern_of_a_name_used_twice_is_found_by_its_ids`
- `a_linked_plate_later_in_the_timeline_gives_no_places`
- `a_single_hole_two_links_away_belongs_to_no_pattern`
- `copies_of_pins_whose_holes_are_gone_are_hidden_too`
- `insert_part_follows_the_pattern_of_a_countersink_that_is_picked`
- `insert_part_tells_two_holes_of_one_pattern_apart`
- `parts_in_the_holes_of_two_stacked_plates_are_told_apart`
- `pins_go_with_the_hole_their_pattern_copies`
- `pins_stay_when_their_cut_only_gets_deeper`
- `screws_do_not_follow_the_pattern_of_another_design_two_links_away`
- `screws_follow_a_linked_plate_whose_body_was_moved_after_its_holes`

## Sätze der Beschreibung, die sich ändern

1. Bisher: "A pattern of a linked design is found again by its own feature number there (a design never gives a number twice), and by its name as well when the link is pointed at another design."
   Neu: "A pattern of a linked design is found again by its own feature number there (a design never gives a number twice), and by its name as well when the link, or a link between two designs, is pointed at another file."
2. Neu hinter dem Absatz zu Insert Part: "All picked holes must be copies of the same hole, on the same placed part. With two equal plates on each other, the screws follow the plate that was picked."
3. Neu dahinter: "A part that no joint holds goes with its hole, also when the hole itself is moved in the plate."
4. Unter "Scripts and agents" ergänzen: "Where a name is not unique in its part, `pattern` takes the list of ids that the refusal gives."
5. Unter "Limits" ergänzen: "Paste New makes a copy of a linked part that is not linked. Screws that follow its holes are pasted where they stand, as separate placements without the pattern, and the reply says so."
6. Prüftabelle, Commit und Integrationsstand sind neu.

`pr-text/44337.md` enthält diese Sätze schon.


## Grenzen, die bleiben

- Eine Unterlegscheibe und eine Mutter ohne die Schraube, an zwei aufeinanderliegenden Platten, zählen als verschiedene Löcher (9). Nichts verbindet sie dann.
- Eine Verknüpfung über zwei Stufen, die mit einem früheren Stand dieses Zweigs gelesen wurde, braucht einmal Update Links, bevor sich ihre Löcher anklicken lassen (6).
- Ein Entwurf mit einem Feature-Muster vor einem Move, der mit einer älteren Version gespeichert wurde, wird beim Öffnen einmal neu ausgewertet (3).

## Was nicht gelaufen ist

- `cargo xtask ci`, der Browser-Bau, Windows und macOS.
- Die vollständigen Testläufe von `solidcraft-engine` und `solidcraft-ui-egui`.
