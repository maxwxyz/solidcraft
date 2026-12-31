# 45414, die zwei Bot-Hinweise

SHA: `b93b42e9e73dd8199e3be3303a3e03680bdf3597` (ein Commit direkt auf `c18226a898`)

Save As Mesh und Send to Slicer bekommen die Körper der Zeile jetzt direkt ins Fenster, ohne den Umweg über die Auswahl und deren Grenze von 10.000, und der Name der Zeile bleibt auch bei anderer Reihenfolge der Körper. Dabei fiel ein zweiter Weg zum selben Fehler auf und ist mit behoben: War im Browser noch eine Bauteilzeile angewählt, etwa die oberste, kamen deren Körper bei einer Gruppe dazu. Offen bleibt eine Grenze der Befehle selbst: Sie nehmen höchstens 10.000 genannte Körper, darüber geht das Fenster richtig auf, das Speichern wird aber mit Meldung abgelehnt und schreibt nichts, auf main ist das nach Select All genauso.

## Antwort zu 5109928633 (context_menu_browser.rs)

Correct, fixed in b93b42e9e7. The window now gets the row's bodies directly instead of through the selection, so the limit of `select.set` no longer matters there and an earlier selection can't get in. The same change covers a second way to get wrong bodies: a component still picked in the Browser was added to a group's bodies.

The export commands themselves accept at most 10,000 named bodies. Above that the window opens with the right bodies, and saving is refused with a message and writes nothing. That is the same on main after Select All, and I left the commands alone here.

Tests: `the_mesh_rows_take_more_bodies_than_a_selection_holds` (10,007 bodies) and `the_mesh_rows_leave_out_a_component_picked_before`. Both fail without the fix.

## Antwort zu 5109928641 (dialogs_save_mesh.rs)

Correct, fixed in b93b42e9e7. The bodies are compared as a set, so the row's name stays when the same bodies are picked in another order. With other bodies the name is the first body's, as before.

Test: `save_as_mesh_offers_the_rows_name_for_the_rows_bodies`. It fails without the fix.

## Geprüft auf b93b42e9e7

- Fenster: alle Tests zu Menüs, Browser, Export und Mesh, 1952 bestanden, keiner durchgefallen. Die drei neuen Tests sind mit dem Code von `c18226a898` rot.
- Clippy für `solidcraft-ui-egui` mit `--all-targets`, wegen des Speichers in zwei Hälften der Testdateien, ohne Befund.
- rustfmt für die geänderten Dateien, `cargo xtask lists`.

Zeile für den PR-Text unter „Validation“, falls gewünscht:

> After the review, on `b93b42e9e7`: all window tests of menus, Browser, export and mesh, 1952 passed, none failed; Clippy with `--all-targets` for the window, no warnings.

Der Fehler, der schon auf main steckt, liegt als `pr-text/issue-more-than-10000-bodies.md` bei.
