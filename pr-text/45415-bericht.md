# 45415 (Issue 45414), Rechtsklick in der Ansicht

Ein Commit direkt auf `b93b42e9e73dd8199e3be3303a3e03680bdf3597`, ohne main:

`b8f11caa077c32264744585f4fbbce973f974b44` Export only the body under a right-click in the view

## Ergebnis

Der Fehler trifft zu und ist behoben. Ein Rechtsklick in der Ansicht auf einen nicht gewählten Körper exportiert nur diesen Körper, auch wenn vorher das Design oder eine Komponente im Browser gewählt war. Dasselbe gilt für Save As Mesh und Send to Slicer.

## Änderung

Alles in `crates/ui-egui/src/context_menu.rs`:

- **`select_under`** leert `picked_components`, wenn es die Auswahl ersetzt, wie `viewport::select`. Ein Rechtsklick auf etwas Gewähltes behält beides.
- **`restore_picked`** muss die Komponentenzeilen zurückbringen. Es stellt die Auswahl wieder her, wenn man Select Other wählt oder wenn der Webbrowser sein eigenes Menü öffnet. `MenuSelection` führt sie dafür mit.
- **Zeichnungsblatt:** Dort bleiben die Komponentenzeilen gewählt, wie bisher.

Andere Befehle im Menü der Ansicht lesen `picked_components` ebenfalls, zum Beispiel Delete. Auch sie nehmen nach so einem Rechtsklick die vorher gewählte Komponente nicht mehr mit.

## Tests

In `menu_tests.rs`, alle mit einem echten Rechtsklick auf Pin in der Ansicht:

| Test | Prüft | Ohne die Änderung |
|---|---|---|
| `a_right_click_in_the_view_writes_only_the_body_it_is_on` | Design-Zeile angeklickt oder Bracket gewählt, dann Rechtsklick auf Pin: die Datei enthält nur Pin, die Netz-Zeilen nehmen nur Pin | rot: alle 7 Körper statt Pin |
| `select_other_picks_the_components_again_that_the_right_click_let_go` | Select Other bringt Auswahl und Komponente zurück | rot: die Komponente wird nicht losgelassen |
| `a_right_click_on_a_selected_body_keeps_the_component_picked_with_it` | Pin und Bracket gewählt: beide gehen in die Datei | grün, wie erwartet: sichert das bisherige Verhalten |

Dazu eine Zeile in `a_right_click_lists_every_object_under_the_pointer_and_keeps_the_chosen_one` (`drawing_sheet_page_tests.rs`): Auf dem Blatt bleibt die Zeile gewählt. Auch das ist ohne die Änderung grün.

## Was lief

| Was | Ergebnis |
|---|---|
| Fenster, Bibliothek: Menüs, Export, Browser, Select Other, Zwischenablage, Ansicht, Zeitleiste, Zeichnungsblatt | 2.897 bestanden |
| Fenster, Szenarien und Integrationstests | 382 bestanden |
| `cargo clippy -p solidcraft-ui-egui --all-targets` mit `-D warnings`, in zwei Hälften der Tests, dazu einmal ohne Tests | ohne Befund |
| `cargo fmt --all --check`, `cargo xtask` ui-containers, lists, ui-modules, ui-text-ids, layers, mesh-decisions | bestanden |

Nach dem großen Lauf habe ich zwei Zeilen in einer Testhilfe umgeschrieben, weil `ui-containers` sie ablehnte. Danach liefen die Export- und Rechtsklick-Tests (42 bestanden), Clippy für die Hälfte mit `menu_tests.rs`, fmt und die `xtask`-Prüfungen außer layers und mesh-decisions noch einmal.

Nicht gelaufen: die übrigen Bibliothekstests des Fensters, die Tests der anderen Crates (dort ist nichts geändert) und `cargo xtask ci`.

## Für den PR-Text

- Neue Zeile in der Tabelle "Right-click on / It takes": `| A body in the view that isn't selected | only itself |`
- "No existing test was changed" stimmt nicht mehr ganz: Der Test für das Zeichnungsblatt hat eine Prüfung mehr.

## Antwort an den Reviewer (englisch, Vorschlag)

> Fixed in b8f11caa07. A right-click in the view that replaces the selection now lets go of the components and the design picked in the Browser, as a click does, so Export, Save As Mesh and Send to Slicer take only the body under the pointer. A right-click on something selected keeps both, and Select Other brings both back. `a_right_click_in_the_view_writes_only_the_body_it_is_on` picks the design's row, right-clicks Pin in the view and reads the file. It fails without the change.

## Fund, nicht behoben

Auf dem Zeichnungsblatt schlägt Delete fehl, wenn vorher eine Komponente im Browser gewählt war: Rechtsklick auf eine Notiz, Delete, und es kommt "a drawing's objects are deleted apart from the model's: select one or the other". Gelöscht wird nichts. Nachgestellt mit einem vorübergehenden Test auf `b93b42e9e7`. Ein normaler Klick auf dem Blatt lässt die Komponente los, der Rechtsklick nicht.

Es ließe sich beheben, indem `select_under` auch auf dem Blatt loslässt. Das habe ich wegen der Vorgabe zum Blatt gelassen.
