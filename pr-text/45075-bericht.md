# Bericht zu 45075: drei Hinweise

Saubere Commits, direkt auf `9bf1362a15`, ohne `pr-text` und `pr-pictures`:

| Commit | Hinweis |
|---|---|
| `b4e02a6d49` Replace Component names what outside the old part is built on it | 5106025589 |
| `708c9520b6` A copied component's published plane or axis is on the copy | 5106025583 |
| `06594277d2` Robot export: a joint on a forwarded reference is on the part that moves | 5106025592 |

Alle drei Hinweise stimmen. Jeder ist zuerst auf dem alten Stand nachgestellt worden.

## 5106025589, Replace Component

**Nachgestellt:** Skizze in `Old`, Extrusion daraus im Design. Die Vorschau meldete `removes_component: true` und keine Probleme, nach dem Ersetzen war die Extrusion weg.

**Entscheidung, weicht vom Vorschlag ab:** Das Ersetzen wird abgelehnt, solange außerhalb etwas auf der alten Komponente aufbaut. Vorschau und Befehl nennen jedes betroffene Feature, zum Beispiel "Extrude1 is built on Old in this place: it would be lost or move". Die alte Komponente bleibt damit an ihrem Platz im Design, "Replace" bleibt aus.

**Grund:** Ich hatte zuerst gebaut, dass ersetzt wird und die alte Komponente ohne Platzierung im Design bleibt. Dann verschwindet zwar nichts, aber die Extrusion springt still: im Test von x = 120 bis 125 mm auf x = 20 bis 25 mm. Was auf einer Komponente aufbaut, folgt deren erster Platzierung, und ohne Platzierung gibt es keine Lage mehr. Außerdem zeigt der Browser nur Platzierungen, die Komponente wäre dort nicht zu sehen.

**Zusätzlich gefunden und behoben:**

- Derselbe Sprung passierte, wenn die erste von mehreren Platzierungen ersetzt wurde. Auch das wird jetzt abgelehnt. Eine weitere Platzierung lässt sich ersetzen, weil sich dabei nichts ändert.
- Eine Skizze auf einer Fläche der alten Komponente wird auch dann genannt, wenn die Historie davor zurückgestellt ist.
- Verknüpfte Teile, die nur in der alten Komponente platziert sind, gehen mit ihr. Das ist wie beim Löschen, die Vorschau nennt sie jetzt (`removes_parts`).

**Texte:** Kein neuer Katalogtext. Das Fenster nutzt den vorhandenen Satz `published.removes` auch für die mitgehenden Teile, der Grund kommt wie die übrigen Gründe als Meldung des Befehls (Englisch).

## 5106025583, Kopie einer Komponente

**Nachgestellt:** In der Kopie waren `Mount` (Konstruktionsebene) und `Pin` (Konstruktionsachse) nicht auffindbar.

**Behoben** nur für veröffentlichte Referenzen: Ebene, Achse und Kante zeigen auf die Kopie. Der Test verschiebt danach die Ebene der Kopie, das Original bleibt stehen.

**Gewöhnliche Gelenkursprünge:** Derselbe Fehler besteht schon auf der Basis `f7cc52b4b3`, dort gebaut und nachgestellt. Nicht geändert, siehe `pr-text/issue-copied-joint-origin.md`. Der Fork-`main` ist älter als diese Basis, auf einem neueren Upstream-`main` habe ich nicht geprüft.

## 5106025592, Roboterexport (URDF)

**Geklärt, der Hinweis stimmt:** Das Gelenk hing an der Unterbaugruppe (`unit`) statt am bewegten Teil (`Car`). Das betrifft flexible verknüpfte und gewöhnliche verschachtelte Unterbaugruppen.

**Behoben:** Das Gelenk sitzt am bewegten Teil, wenn in der Unterbaugruppe ein Gelenk oder eine starre Gruppe darauf wirkt. Exportierte Rahmen (`Tip`) folgen mit. Bei starren Unterbaugruppen, oder wenn sich innen nichts bewegt, bleibt es wie bisher an der Unterbaugruppe.

**Grenze:** Weitere Platzierungen einer gewöhnlichen Komponente schreibt der Export als feste Kopien. Dort bleibt das Gelenk an der Komponente.

## Geprüft

Stand `06594277d2`, Linux:

- Engine: die 28 Tests zu veröffentlichten Referenzen (7 neu) bestehen. Gelenke, Bewegung, Komponenten, Platzierungen, Löschen, Auswahl, Skripte, Schemas und gespeicherte Modelle: 3,681 bestanden, 0 Fehler. Die Gruppen liefen kurz vor den Commits mit demselben Programmcode, danach änderten sich nur zwei Testzeilen.
- Ausgelassen ist dort `a_fillet_on_a_spline_edge_fits_a_window_threads_stack`: Stapelüberlauf im Bau ohne Optimierung. Auf der Basis nicht nachgeprüft.
- Oberfläche: 6 Tests zu veröffentlichten Referenzen (1 neu) bestehen. Dialoge für Gelenke und Baugruppen, Menüs, Browser, Suche, Übersetzungen, Steuerkanal: 1.765 bestanden, 0 Fehler.
- `solidcraft-doc` 3.571 und `solidcraft-io` 1.791 bestanden, 0 Fehler.
- Clippy mit `--all-targets -D warnings` für doc, io, engine und ui-egui sauber. wasm: 63 Crates bauen.
- `xtask` lists, i18n, layers, app-geometry, mesh-decisions, ui-containers, skills in Ordnung.

Nicht erneut gelaufen: Tests von `solidcraft-mcp` und `solidcraft-cli`, die ganzen Engine- und Oberflächentests, der Webtest. Neue Bilder gibt es nicht, der Ablehnungsgrund erscheint in der vorhandenen Fehlerzeile.

## Zeilen, die im PR-Text zu ändern sind

**Change, Punkt "Replace a part"**, am Ende anfügen:

> When something outside the old part is built on it, for example an extrusion made from one of its sketches, the replacement is refused and names it, because it would be lost or move. The old part stays where it is. Linked parts that go with the old part are named too.

**Change**, nach dem Punkt "When something is lost" anfügen:

> - **Copy and export**: a copied component publishes its own planes, axes and faces. In a robot export, a joint on a passed-on reference is on the part that moves, not on the subassembly around it.

**Validation**, erster Satz:

> Run on Linux at commit `06594277d2`, base `f7cc52b4b3`, unless a row says otherwise.

**Validation, Tabelle**, diese Zeilen ersetzen:

> | `solidcraft-engine`, the 28 new tests (`cmd::published`) | all pass |
> | `solidcraft-engine`: joints, motion, components (copy, extract, link, reparent), occurrences, delete, selection, script, schema and saved models | 3,681 pass, 0 fail, one left out (below) |
> | `solidcraft-ui-egui`, the 6 new tests (`published_refs`) | all pass |
> | `solidcraft-ui-egui`: joint and constrain dialogs, menus, browser, search, translations, control channel | 1,765 pass, 0 fail; an earlier, wider run at `c5998cc513` had 2 failures (below) |
> | `solidcraft-io` | 1,791 pass, 0 fail |
> | `solidcraft-mcp`, at `c5998cc513` | 367 pass, 0 fail |
> | `solidcraft-cli`: `action_matrix`, `integration`, at `c5998cc513` | 29 and 233 pass; one fails only as root (below) |

In der letzten `cargo xtask`-Zeile gelten lists, i18n, skills, layers, app-geometry, mesh-decisions und ui-containers für den neuen Stand, die übrigen für `c5998cc513`. Clippy-, wasm- und `solidcraft-doc`-Zeile bleiben.

**Validation, "Tests that failed here"**, ergänzen:

> - `cmd::edit::tests::a_fillet_on_a_spline_edge_fits_a_window_threads_stack` overflows its stack here, where the engine is built without optimisation. It was left out of the run. Not checked on the base.

**Integration status**, anfügen:

> Three commits on top of `9bf1362a15` answer the review notes.
