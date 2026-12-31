# Bericht zu 44987 (#36554)

Grundlage: 785d29531f auf `claude/pmi-view-membership`. Die neuen Commits sitzen direkt darauf, `main` ist nicht eingemischt.

## Commits

- `b69cc69a9bf0f8be8e7afff602c4ed02653e46ff` Annotation planes: keep a dimension whose geometry is missing now when its plane moves
- `480233adbf6f1bf99fd9a2682b3da07897feb6aa` PMI views: the view restored last stays it through Undo and when a view without PMI is saved
- `d376d2488ec776dffe56a9ffc40ff536338bf5a2` PMI views: a change made while the design is rebuilt waits for it
- `f237bb7ade488008f430c0e8c83cc11ab90ee49c` Browser: a click on a PMI row under a view lets go of what was selected before
- `638817fb15460f066b2273cbab1c2b608c4b564a` Test that a picture from a named view leaves the PMI shown as it was

Auf dem Sitzungszweig `claude/quirky-curie-belyk9` hängen sie über einen Merge-Commit, der nur `pr-text/` und `pr-pictures/` dazubringt. Für den PR-Zweig bitte nur die fünf Commits nehmen, nicht den Merge.

## 1. Schwerer Hinweis (5105552127): stimmt, behoben

**Nachgestellt vor der Korrektur**, Quader mit zwei Bohrungen, Ebene „Front“, vordere Fläche ganz projiziert, ⌀12 mit Toleranz ±0.1:

| Fall | Ergebnis vorher |
|---|---|
| Bohrung unterdrückt, Ebene um 20 mm versetzt, Bohrung wieder an | ⌀12 samt Toleranz weg, ohne Meldung |
| dasselbe mit einem Bezug am Maß | abgelehnt: „it controls dimension `k1`, which isn't a size dimension on its plane“ |
| Maß direkt auf der Bohrungskante statt auf der projizierten Fläche | Maß blieb erhalten |

Betroffen war also nur ein Maß auf einer ganz projizierten Fläche.

**Korrektur:** `put_on` sichert nach dem Muster von `refresh_for_edit` mit `keep_dimensions`. Die aufgehobene Geometrie wird vorher in die Koordinaten der neuen Ebene umgerechnet, damit sie im Modell am selben Ort bleibt.

**Zusätzlich:** Fehlt die Geometrie eines Maßes gerade, lässt sich nicht prüfen, welchen Wert es auf einer gedrehten Ebene zeigen würde. Bisher wurde das übersprungen, der Wert hätte sich später unbemerkt ändern können. Jetzt wird das Drehen dann abgelehnt und das Maß genannt. Versetzen und Auflegen auf eine gleich ausgerichtete Fläche gehen weiter. Hat die Ebene selbst ihre Fläche verloren, kann man sie weiterhin neu auflegen.

**Test:** `a_plane_moves_with_a_dimension_that_is_lost_now`, vier Fälle: Fläche ganz projiziert oder Kante einzeln, jeweils mit und ohne Bezug und Rahmen am Maß. Geprüft werden Maß, Toleranz, Status und Ansichtszuordnung nach dem Wiedereinschalten.

**Andere Wege geprüft:**

- `annotation.move` verschiebt nur Bezüge und Rahmen und fasst die Skizze nicht an.
- `view.pmi.*` und `view.save` lesen die Einträge aus der gespeicherten Skizze, nicht aus der angezeigten.
- `plane_now` wird sonst nur gelesen: Anzeige, `annotation.list`, `annotation.check`, STEP-Export. Der Export arbeitet auf einer Kopie und nennt fehlende Maße im Bericht.
- Skizzenbefehle auf einer Ebene gehen über `refresh_for_edit` und behalten verlorene Maße.

## 2. Die acht kleinen Hinweise

| Hinweis | Ergebnis |
|---|---|
| 5105552121 Probelauf prüft nicht | Stimmt. Probelauf und Änderung prüfen jetzt dasselbe. Test `a_dry_run_of_a_planes_new_place_is_refused_as_the_edit_is` |
| 5105552131 Zuordnung geht beim Neuaufbau verloren | Stimmt. `view.pmi.add` und `view.pmi.remove` warten jetzt auf den Neuaufbau. Die Statuszeile sagt das, statt „Added to view“ zu melden. Test erweitert: `the_pmi_of_a_view_restored_during_the_rebuild_shows_in_the_rebuilt_design` |
| 5105552137 Rückgängig nach Umbenennen oder Löschen | Stimmt. Die zuletzt gewählte Ansicht bleibt es bei Rückgängig und Wiederholen. Eine andere Ansicht, die den Namen einer gelöschten bekommt, zählt nicht als diese. Test erweitert: `the_view_that_shows_follows_its_pmi` |
| 5105552142 Rahmen-Kennung nicht geprüft | Stimmt. Der Test vergleicht jetzt die gespeicherten Kennungen von Bezug und Rahmen |
| 5105552146 Sichtbarkeit des Bezugs nicht geprüft | Stimmt. Der MCP-Test prüft jetzt den Bezug selbst über `view.save` mit `pmi: "shown"` |
| 5105552151 Ansicht ohne PMI speichern | Stimmt. Neue PMI kommen danach weiter in die zuletzt gewählte Ansicht. Test erweitert: `new_pmi_joins_the_view_restored_last` |
| 5105552154 Zuletzt gewählte Ansicht nach dem Neuaufbau | Stimmt. Sie bleibt erhalten, auch bei einer Ansicht ohne PMI, einer Standardansicht und in einem Tab im Hintergrund. Der Hintergrundtab hat keinen eigenen Test |
| 5105552161 Alte Auswahl bleibt bei Klick auf PMI-Zeile | Stimmt. Der Klick löst jetzt jede andere Auswahl. Test erweitert: `a_named_view_lists_its_pmi_and_delete_takes_it_out_of_the_view` |

Kein Hinweis war falsch.

**Nicht geändert, weil schon vorher so:** `view.save`, `view.rename` und `view.delete` laufen während des Neuaufbaus weiter sofort und gehen dabei verloren. Das gilt auch für „New Named View“ im Menü „Show in View“. Es gehört zum allgemeinen Verhalten der `view.*`-Befehle und braucht einen eigenen PR.

## 3. Prüfungen

Stand 638817fb15, Linux:

- **Engine, alle Unit-Tests:** 14533 bestanden, 9 durchgefallen, 56 ausgelassen. Einzeln wiederholt bestehen 7 der 9. `fillet_fit_taper_closes_to_a_point` steht in `tests/KNOWN_FAILING_TESTS`. `a_failed_save_keeps_a_drawing_files_link_and_what_it_cannot_read` scheitert, weil hier als root getestet wird. Als normaler Benutzer habe ich ihn nur am früheren Stand laufen lassen, dort bestand er.
- **Oberfläche, alle Unit-Tests:** 12881 bestanden, 3 durchgefallen, 61 ausgelassen. Einzeln bestehen alle 3.
- **Voller Testbau von `solidcraft-engine`, in Teilen:** das Unit-Testprogramm und alle sieben Testdateien (`atomic_commands`, `step_export_regressions`, `integration`, `weld_timing`, `weld_curved_app_joint`, `weld_curved_frame_times`, `weld_curved_frame_upper`) sind gebaut. Die sieben Dateien: 152 bestanden, 21 ausgelassen.
- **MCP, alle Unit-Tests:** 335 bestanden.
- **Clippy** mit `--all-targets -D warnings` für Engine, Oberfläche und MCP: ohne Befund.
- **Formatierung, `lists`, `ui-containers`, `layers`, `app-geometry`, `mesh-decisions`, `skills`:** sauber.
- **Nicht erneut gelaufen:** `i18n`, `kernel-cases`, `assets` und `wasm` (zuletzt bestanden bei d9a04fd3ac), das ganze `cargo xtask ci`, Windows, macOS. Die geänderten Abläufe habe ich über Tests geprüft, nicht noch einmal von Hand in der App.

## 4. Zeilen für den PR-Text

Es gibt keine neuen Oberflächentexte, also nichts zu übersetzen. Neu ist eine englische Fehlermeldung der Engine. Die Bilder bleiben gültig.

Unter **New items join the view you work in** ersetzen:

> - A view that keeps only its camera stays as it is. So do standard views.

durch:

> - A view that keeps only its camera stays as it is. So do standard views. Saving a view without PMI does not change which view new items join.
> - Undo and Redo of a rename or a deletion keep the view you work in.

Unter **Annotation planes** an den Punkt **Edit Plane** anhängen:

> When the geometry of a dimension is missing now, for example because its hole is suppressed, the plane can be set back but not turned. The dimension, its tolerance and its views stay saved and work again when the geometry is back.

Unter **Validation** ersetzen:

den ganzen Abschnitt durch den aus `pr-text/36554.md`. Dort sind auch die beiden Änderungen oben schon eingetragen.
