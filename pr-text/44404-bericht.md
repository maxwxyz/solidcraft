# Bericht zu PR 44404 (#36518), Hinweise vom Zweig `claude/auftrag-hinweise-0616`

Neuer Kopf: `3ff81022dcca5e423b7affd21e5d5f2489fa31bf`, drei Commits auf `416334593b15a10c56642302ae1ecc6e7c86c4ba`. Er liegt auf `claude/wizardly-dijkstra-mupgxu` (als zweiter Elternteil des Commits "Carries #36518 follow-up"). Der PR-Zweig wurde nicht gepusht und kann per Fast-Forward auf den neuen Kopf gesetzt werden.

| Commit | Inhalt | Hinweise |
|---|---|---|
| `8b5fd5b00e420e0b31e629acb9045cb3170d952c` | Ebenenprüfung mit den gewählten Abschnitten, Abstandsrechnung in `cad-geom` | 5106191927, 5106191931 |
| `2c6434bba45e37e8be46b7ad344447c4a9ad9190` | Teilen und Runden von 3D-Linien, Nummern der Wände | 5106191933, 5106191920 |
| `3ff81022dcca5e423b7affd21e5d5f2489fa31bf` | Fenster beim Bearbeiten | 5106191936, 5106191942 |

## Antwort je Hinweis

Die Antworten sind auf Englisch, damit sie übernommen werden können.

### 5106191933 (geteilte 3D-Linie): zutreffend, behoben

Nachgestellt auf `416334593b`: Steg 5 mm hoch, 2 mm dick auf einer 30 mm langen 3D-Linie, Linie bei 15 mm geteilt. Ergebnis 150 statt 300 mm³, ohne Meldung.

> Correct, and fixed in `2c6434bba4`. A rib or web now follows every piece of a broken 3D line, and the arc of a 3D fillet between two of its lines. The piece that keeps the line's id keeps the wall's number, so references to that wall stay. Tests: `a_wall_along_a_3d_line_keeps_its_length_when_the_line_is_broken` (300 mm³ before, after and reopened; 150 mm³ without the fix) and `a_rib_along_two_3d_lines_goes_round_their_fillet`.

### 5106191920 (Nummer neu vergeben): zutreffend, behoben

Nachgestellt auf `416334593b`: Platte 30 × 20 × 10 mm, Stege auf Vorder- und Hinterkante, Fase von 1 mm auf dem hinteren Steg. Hinterkante entfernen: Fase fehlt, richtig. Rechte Kante dazu: Die Fase saß ohne Meldung auf dem neuen Steg (6485 mm³). Mit dem Fix bleibt sie als fehlend gemeldet (6495 mm³).

> Correct, and fixed in `2c6434bba4`. The rib saves the highest number it has given out in `last_number` once no curve has it, so a number is never given twice. It is part of the same pending format entry, and ribs saved without it read 0. The number also survives when the rib goes over to a sketch and back. Two curves with one number in a damaged file are refused with the reason. Tests: `a_new_edge_of_a_web_does_not_take_the_number_of_one_taken_out` (also reopened) and `a_rib_whose_curves_share_a_number_is_refused`.

Grenze: Wurde in einem Entwurf aus einem früheren Stand dieses PR schon eine Kurve entfernt, steht ihre Nummer nirgends mehr. Dort zählt die höchste noch vorhandene. Ausgelieferte Versionen betrifft das nicht.

### 5106191927 (ganze Kurve statt Abschnitt): zutreffend, behoben

> Correct, and fixed in `8b5fd5b00e`. `growth_plane` takes each curve with its interval, and only the picked piece decides the plane. Test: `a_curve_outside_its_piece_does_not_tilt_the_plane`.

### 5106191931 (Abstandsrechnung in `laid_in`): zutreffend, behoben

> Correct, and fixed in `8b5fd5b00e`. The calculation is now `reach_from_origin` in `cad-geom`. `project_sketch_wire` had the same lines and uses it too.

### 5106191936 (Plane nach dem Leeren von Curves): zutreffend, behoben

Der eigene Test hatte den Rest von Hand entfernt und den Fehler so verdeckt. Diese Zeile ist weg, der Test schlug ohne den Fix fehl.

> Correct, and fixed in `3ff81022dc`. Clearing Curves also forgets the saved edges, and Plane is asked for only while an edge or 3D curve is still picked. The test no longer removes the leftover by hand. New test: `an_edited_rib_goes_from_an_edge_to_a_sketch_line`.

### 5106191942 (Kante im verschobenen Teil): zutreffend, behoben

In der laufenden App nachgestellt: Rippe auf einer Kante neben einer Kerbe, Teil verschoben, Kerbe unterdrückt. Vorher stand im Fenster "Missing edge" und OK war gesperrt. Jetzt ist die Kante gewählt und OK frei. Die Fläche in Plane hatte denselben Fehler und ist mit behoben.

> Correct, and fixed in `3ff81022dc`. Saved edges are looked up on the bodies as the design shows them, in the frame their points are in. The face of Plane is looked up the same way. Test: `an_edited_rib_finds_the_edge_of_a_moved_part`.

### 5106191912 (ATTRIBUTION): trifft nicht zu

> No row is needed: `needs_attribution` in `xtask/src/assets.rs` leaves out `assets/locales/pending/`, because these files are folded into the catalogs, which have their rows. `cargo xtask assets` passes.

586 von 957 Dateien in diesem Ordner haben keine Zeile.

## Was lief

Der alte Fehler ist so belegt (Produktcode von `416334593b`):

| Fall | Beleg vor dem Fix |
|---|---|
| Geteilte Linie | Test schlug fehl: 150 statt 300 mm³ |
| Plane nach dem Leeren von Curves | beide Tests schlugen fehl |
| Neu vergebene Nummer | gleicher Ablauf in der App: Fase auf dem falschen Steg, 6485 mm³ |
| Kante im verschobenen Teil | gleicher Ablauf in der App: "Missing edge", OK gesperrt |
| Rundung zwischen zwei 3D-Linien | nicht belegt, nur im Code gesehen |
| Ganze Kurve statt Abschnitt | nicht belegt, nur im Code gesehen |

Die Tests zu Nummern, verschobenem Teil und Rundung hatten im Lauf gegen den alten Stand noch Aufbaufehler. Sie sind berichtigt und bestehen mit dem Fix, liefen aber nicht noch einmal gegen den alten Stand. Die Sollwerte sind von Hand gerechnet.

Nach den Testläufen wurde nur ein Kommentar in `rib-along-edges.rs` neu umbrochen; Formatprüfung und `scripts/test-format-pending.sh` liefen danach noch einmal.

Neuer Text `ui.rib_curves_same_number` in en, ar, de, he, ja, ko, vi und zh.

Nicht gelaufen: `cargo xtask ci` als Ganzes, wasm-Bau, die vollständigen Testreihen von `solidcraft-engine` und `solidcraft-ui-egui`, die Commits einzeln (gebaut wurde nur der gemeinsame Endstand), Öffnen eines neuen Entwurfs im letzten Release.

Fremde Fehler: keine neuen gefunden.

## Zeilen, die im PR-Text zu ändern sind

`pr-text/36518.md` enthält die Änderungen schon.

### 1.

Bisher:

```text
- [x] **The references are kept** through edits, undo, saving and reopening, in a moved component, in copies (pattern and mirror) and when pasted with their body.
```

Neu:

```text
- [x] **The references are kept** through edits, undo, saving and reopening, in a moved component, in copies (pattern and mirror) and when pasted with their body. When a 3D sketch line is broken, the wall follows every piece. When two lines get a fillet between them, it follows the arc too.
```

### 2.

Bisher:

```text
**Saved designs.** A rib saves its edges in a new field `along` (`crates/doc/src/format/pending/rib-along-edges.rs`).
```

Neu:

```text
**Saved designs.** A rib saves its edges in a new field `along` (`crates/doc/src/format/pending/rib-along-edges.rs`). Each edge has a number that names the faces of its wall. When the edge with the highest number is taken out, a second new field `last_number` keeps that number, so no later edge gets it. A chamfer on the old wall then says that its edge is gone, and does not move to another wall. Ribs saved without the field read it as 0.
```

### 3.

Bisher:

```text
Test change: the four ribs built by hand in `crates/doc/src/tests.rs` say `sketch: Some(…)` and `along: None`, because a rib can now have no sketch.
```

Neu:

```text
Test change: the four ribs built by hand in `crates/doc/src/tests.rs` say `sketch: Some(…)`, `along: None` and `last_number: 0`, because a rib can now have no sketch.
```

### 4.

Bisher:

```text
| Chamfer of 1 mm on the edge, made before the rib |
```

Neu:

```text
| Web 5 mm tall and 2 mm thick along a 3D line of 30 mm, then the line is broken in the middle | 30 · 5 · 2 = 300 mm³ before and after, and after reopening |
| Rib along 3D lines of 30 and 20 mm that meet at a right angle, then a fillet of 5 mm between them | (25 + 15 + 5 · π / 2) · 5 · 2 mm³ |
| Chamfer of 1 mm on the edge, made before the rib |
```

### 5.

Bisher:

```text
a moved component, a pasted body, each refusal
```

Neu:

```text
a moved component, a pasted body, a chamfer on the wall of an edge that is taken out and replaced, each refusal
```

### 6. Validation, von "Tests run:" bis vor "Not run:"

Ganz ersetzen durch:

```text
Tests run on `3ff81022dcca5e423b7affd21e5d5f2489fa31bf` (after the test runs only a comment in `rib-along-edges.rs` was wrapped anew):

- `solidcraft-doc` library tests, all: 3473 passed, 41 ignored.
- `solidcraft-engine` library tests with rib, web, walls, pasted, features_more, schema, contract, spec, catalog or edit in their name: 2428 passed, 2 ignored.
- `solidcraft-engine` integration tests with rib, web, schema, length, spec, catalog, features_more, pattern, mirror, clipboard or paste in their name: 1145 passed, 1 failed, a `sheet_3d_first` check listed in `tests/KNOWN_FAILING_TESTS`.
- `solidcraft-ui-egui` tests with rib, web, missing_edge, command, dialogs, icon, i18n, preselect, timeline or workspace in their name: 3953 passed, 8 ignored, 2 failed. `progressive_image_controls_route_to_the_registered_host` found too little free memory on the test machine and passed three times when run alone. `a_feature_taken_from_a_saved_design_shows_no_time_until_it_is_evaluated_again` needs the `trust-unknown-source` feature, which this run did not have.
- solidcore tests of `curve_plane`: 7 passed in `solidcore-ops`, 2 in `solidcore-kernel`.
- Clippy with `-D warnings --all-targets`: no errors in `solidcraft-kernel-api`, `solidcraft-kernel-solidcore`, `solidcraft-kernel`, `solidcraft-doc`, `solidcraft-engine`, `solidcraft-ui-egui`, `cad-values`, `cad-geom`, `solidcore-kernel` and `solidcore-ops`.
- `cargo xtask` `fmt --check`, `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `ui-modules`, `skills`, `assets`, `icons`, `i18n --check --no-registry`, `licences --check`, `scripts/test-format-pending.sh` and `solidcore/scripts/ci/check_panic_sites.py`: passed.
```
