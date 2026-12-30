# PR 44070 (Issue 40203): Korrekturen nach der Review

Endstand: `46f7bd8470868c448014f19046fad54a522f63a8`, bereit zur Übertragung auf `claude/named-selection-input`. Alle drei Commits hängen per Fast-Forward an dessen Kopf `03a64f08599ffa9f938034f23979319e4cdc4758`:

1. `66d53c2a9710934ffe49d590bd0d3e793c3067f1`: die 15 Bot-Hinweise
2. `8cc2cf173fa8e66532dc917ed93fdfdc7b552010`: Dogbone, unterdrückte Erzeuger, Meldung im Fenster, zwei Tests
3. `46f7bd8470868c448014f19046fad54a522f63a8`: Merge von main (`4ef038ed4f1dd7361d68673e509be0ad876d1677`, `claude/up-main-1230`)

Beim Ablegen dieses Berichts stand der PR-Zweig schon auf `594fca8694`. Darin ist der Inhalt der drei Commits als `14101d1f1c`, `1caefcbc49` und `53049a809e` übertragen, der Baum von `53049a809e` ist gleich dem von `46f7bd8470`. Der danach geholte Stand von main (`352d0099b9`) wurde hier nicht getestet.

Der PR-Text dazu liegt in `pr-text/40203.md`.

## Commit 2: Nachbesserungen

1. **Dogbone ohne Körper (5093274831).** Traf zu: Das `?` verließ `lost_edges` vor dem Abfangen. Behoben, der Dogbone ändert jetzt nichts und warnt, auch nachdem seine Auswahl gelöscht ist.
   Test: `a_linked_dogbone_without_its_body_changes_nothing_and_warns`
2. **Alle Kanten von einem unterdrückten Feature.** Fillet, Chamfer und Dogbone mit Verknüpfung ändern nichts und warnen, wie die Flächenfeatures. Ein Fillet oder Chamfer mit einzeln gewählten Kanten behält den Fehler „nothing to blend: … is suppressed“.
   Test: `a_linked_feature_whose_edges_are_suppressed_changes_nothing_and_warns`
3. **Meldung in den übrigen Fenstern (5093274893).** Ist die ganze Auswahl von späteren Features, nennt das Fenster das Element und den Erzeuger mit dem Text der Engine. Sind die Elemente nur weg, bleibt der bisherige Hinweis auf Unlink oder Update.
   Test: `a_window_whose_named_selection_is_made_later_names_the_maker`

## Tests zu den Punkten 1 bis 4 von bherbruck

| Punkt | Test |
|---|---|
| Strenge Prüfung von `solid.shell` über `schema::issues` | neu: `the_parameter_check_takes_a_named_selection`, bisher nur über MCP geprüft |
| Unlink mit einem verlorenen Element, Kante und Fläche | neu: `unlinking_with_a_lost_item_keeps_the_others` |
| Löschen mit einem oder allen verlorenen Elementen | vorhanden: `deleting_a_selection_with_a_lost_edge_keeps_the_body`, `deleting_a_selection_with_every_edge_lost_changes_nothing` |
| Paste New mit einem verlorenen Element | vorhanden: `a_copied_component_leaves_the_lost_edges_out` |

## Merge von main

Vier Dateien hatten Konflikte, in allen sind beide Seiten erhalten: `eval.rs`, `eval_edge_picks.rs`, `cmd/features.rs` und `cmd/surface.rs`. In den Sprachdateien gab es keine.

Eine Anpassung kam hinzu: main merkt sich beim Extend, ob nummerierte Kanten schon zugeordnet sind (`settle_extension_names`). Ein Extend mit benannter Auswahl macht das jetzt auch (`linked_picks.rs`, `put_on`). Dafür gibt es keinen eigenen Test.

## Bewusste Abweichung

**Klick auf die Browserzeile (5093274881).** bherbruck hielt das alte Verhalten für richtig. Jetzt füllt der Klick nur ein leeres Feld. Sind schon Kanten oder Flächen gewählt, bleibt er wie auf main, damit ein versehentlicher Klick keine Auswahl ersetzt. Ersetzen geht über die Zeile „Edges From“ oder „Faces From“ im Fenster.

## Geprüft auf dem Endstand `46f7bd8470`

| Was | Ergebnis |
|---|---|
| Engine, Integrationstests `unit::cmd` (mit allen zu benannten Auswahlen) | 1553 bestanden, 7 ausgelassen |
| Engine, Integrationstests Format, Schemas, Extend, Dogbone | 909 bestanden |
| Engine, Unit-Tests Skript, Komponentenkopie, Schemas, Vorprüfung | 675 bestanden |
| Engine, Unit-Tests der Flächenfeatures, Muster, Extend, Patch | 769 bestanden, 1 ausgelassen |
| `solidcraft-doc`: Muster, Spiegeln, Auswahl, Format, Dogbone | 342 bestanden, 2 ausgelassen |
| Fenster: Dialoge, Browser, Texte | 1137 bestanden, 2 ausgelassen |
| UI-Szenarien Auswahl, Shell, Chamfer, Fillet | 8 bestanden |
| MCP: `call_command`, `batch` | 84 bestanden |
| Clippy mit `-D warnings --all-targets` für doc, engine, mcp, ui-egui | sauber |
| `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `skills`, `licences --check` | bestanden |
| `scripts/test-format-pending.sh`, Formatierung | bestanden |

Gegenprobe: Ohne die Korrekturen scheitern die beiden neuen Tests zu Dogbone und unterdrückten Kanten, ebenso der Test der strengen Prüfung.

## Nicht geprüft

- `cargo xtask ci` als Ganzes, `cargo xtask i18n` auf dem Endstand, Web-Bau, macOS und Windows. Keine neuen Bilder.
- `a_window_whose_named_selection_is_made_later_names_the_maker` lief nicht gegen den alten Stand. Der alte Text enthält den geforderten Featurenamen nicht.
- `unlinking_with_a_lost_item_keeps_the_others` sichert vorhandenes Verhalten ab, eine Gegenprobe dazu gibt es nicht.

## Commit-Nachrichten

Die Commits enthalten die Zeile `Claude-Session`. Die Vorgabe dieser Sitzung verlangt sie, weglassen kann ich sie nur auf Anweisung von Max.

## Nachtrag: Menü im Browser (Kommentar 8221994630)

Commit: `e7edb66f935aa4f8051e628b7a82fd3015d7eec6`, direkt auf dem PR-Kopf `594fca8694de6a0ba7f3fb6904b3e71b2bf8aff5`. Erreichbar über `claude/dazzling-wozniak-1gsunk`, kein weiterer Merge von main.

- Die erste Liste hat wieder vier Zeilen: Select, Update with Selection, Rename, Delete.
- „Update with Selection“ öffnet ein Untermenü mit „Replace Items“ und „Add Selected Items“, gebaut mit `Item::submenu`. Hinzufügen bleibt ausgegraut, wenn kein Feature der Auswahl folgt.
- Neuer Text `ui.named_selection_replace` in allen acht Sprachen des Katalogs. Befehle und gespeicherter Entwurf sind unverändert.
- Der Aktualisieren-Knopf direkt an der Browserzeile ersetzt wie auf main.
- Neuer Test `both_ways_to_update_a_named_selection_are_in_a_submenu`: prüft beide Listen genau, dazu was ausgegraut ist und was beide Formen tun. Der bestehende Test, der „Update“ auslöst, nimmt den neuen Weg. Kein Szenario klickte die Zeile an.

| Geprüft auf `e7edb66f93` | Ergebnis |
|---|---|
| Fenster-Crate: benannte Auswahlen und Vorkommen, mit dem neuen Test | 63 bestanden |
| Fenster-Crate: Browser, Kontextmenü, Texte | 1386 bestanden, 4 ausgelassen |
| UI-Szenarien: Auswahl, Menü, Browser | 10 bestanden |
| Clippy mit `-D warnings --all-targets` für `solidcraft-ui-egui`, Formatierung | sauber |
| `cargo xtask` `lists --check`, `ui-containers` | bestanden |
| `cargo xtask i18n` | läuft noch |

Nicht gelaufen: `cargo xtask ci` als Ganzes, der Web-Bau, macOS und Windows, der neue Test gegen den alten Stand.

Bilder, aus der App mit diesem Stand:

- `pr-text/40203/11-update-submenu.png`, 1280 × 720
- `pr-text/40203/small-3-update-submenu.png`, 900 × 600
