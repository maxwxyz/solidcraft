# PR 44059: Bericht zu den 19 Bot-Hinweisen

Grundlage ist der Kopf des PR-Zweigs `3f675f0ff8ed70fc583cb9d590ffbdc588a0873b`. Die Korrekturen liegen direkt darauf und sind nur über den Sitzungszweig `claude/blissful-cori-yvm5ob` erreichbar. Auf den PR-Zweig wurde nichts gepusht.

**Commit: `4d2b5a6c693bde8f1223a634894c496f3d7dcebd`** (nur ein Test), darunter `6a7a9d961525746378b758674b637ef9351c0c5f` (App) und `446f4c05aea93a9cb8c3e6018324e95e9368a5d5` (Rechenkern). Der PR-Zweig lässt sich per Fast-Forward darauf setzen.

16 Hinweise sind behoben, einer davon (6) anders als vorgeschlagen. Drei treffen zu, sind aber nicht behoben: 4 und 15 sind zu groß für diesen PR, 5 ist gemessen und dokumentiert. Keiner war gegenstandslos.

**Nebenbei gemessen:** Der veränderliche Abstand ist auf Rundungen zwischen Spline-Wänden langsam. Eine 20 mm lange Rundung mit 1 mm Radius, um 1 bis 2 mm versetzt, braucht voll optimiert auf 4 Kernen 17 Sekunden. Die Zeit geht in den Schrankenbeweis über sehr viele Teilstücke des Netzes; er fragt laufend nach dem Abbruch. Das gehört zur Lösung von Nummer 4 und 5 dazu. Ob der feste Abstand dort schneller ist, wurde nicht gemessen.

## Die fünf schweren

### 1. 5098028911, Richtung einer Skizzenlinie in gedrehter Komponente: behoben
Bestätigt. `offset_path` las die Linie aus dem Modell, das schon in die Komponente umgerechnet war, und rechnete sie noch einmal um. Jetzt kommt nur eine Kante aus dem umgerechneten Modell, alles andere aus dem ursprünglichen.
Test: `an_offset_distance_that_changes_along_a_line_of_another_component` (Engine).

### 2. 5098028934, Einheiten beim Einfügen eines aufgezeichneten Features: behoben
Bestätigt. `settle_recorded` vergleicht jetzt die Einheiten des Zieldesigns. Liest sich dort eine Länge anders, fällt der Verlauf mit einer Meldung weg, die beide Einheiten und die bisherigen Werte nennt. Es bleibt der erste Abstand.
Test: `a_changing_distance_given_on_its_own_keeps_its_lengths_or_is_dropped` (Dokument).

### 3. 5098028960, Dialog verschiebt 0,005 auf 0,01: behoben
Bestätigt. Das Feld lässt jetzt 0 bis 1 zu. Eine Position auf 0, auf 1 oder doppelt wird beim Anwenden mit einer Meldung abgelehnt statt still verschoben. Die Meldung ist neu und steht in allen acht Sprachen in `assets/locales/pending/40206-offset-changing-distance.json`; eine ATTRIBUTION-Zeile braucht sie nicht.
Test: `offset_surface_dialog_keeps_positions_and_adds_free_ones` (UI).

### 4. 5098028996, geprüfte Schranke geht verloren: trifft zu, nicht behoben
`certified_bound()` meldet 0, weil die neue Fläche ohne ihre Definition gespeichert wird. Die Schranke allein anzuhängen wäre eine halbe Lösung: Sie ginge beim Speichern verloren und wäre ohne Definition nicht nachprüfbar.

Umfang: `OffsetDefinition` hält genau einen Abstand als Zahl. Nötig wäre dort ein Verlauf (Richtung mit Polynom, für Kanten die Leitkurve mit den Stützstellen). Betroffen sind `OffsetDefinition` und `KeptDefinition::Offset` (80 Nennungen in 17 Dateien), der Datensatz `OffsetDefinitionRecord` samt Formatversion und Umwandlung (31 Nennungen in 10 Dateien), das Nachprüfen, Verschieben und Spiegeln sowie alle Leser, die mit einem festen Abstand rechnen (Gehrungen, Gewindereichweite, Shell).

Vorschlag: eigenes Issue "keep the definition of an offset by a changing distance". Zuerst nur der Verlauf entlang einer Richtung, weil er schon heute vollständig bewiesen ist. Damit löst sich auch Nummer 5.

### 5. 5098029003, Offset aus dem Netz statt aus der Definition: trifft zu, gemessen und dokumentiert, nicht behoben
Gemessen an einer Rundung mit Radius 2 mm zwischen einer Ebene und Spline-Wänden (40 mm lang), an 3781 Punkten je Fläche gegen die Definition. Toleranz des Körpers: 0,00001 mm.

| Abstand | größte Abweichung |
|---|---|
| 1 mm | 0,000022 mm |
| 5 mm | 0,00011 mm |
| 20 mm | 0,00045 mm |

Die Zusage "innerhalb der Toleranz" gilt für solche Flächen also nicht. Ebenen, Zylinder, Kegel, Kugeln, Tori und reine Spline-Flächen sind nicht betroffen.

- Ablehnen wäre falsch: Eine gewöhnliche Verrundung an einer Freiformwand ist eine gültige Eingabe, und die Abweichung liegt auch bei 20 mm unter 0,001 mm.
- Ein feineres Netz geht nicht ohne Weiteres: `net_of_definition` baut nur auf den vorhandenen Stationen.
- Die saubere Lösung ist dieselbe wie bei Nummer 4.

Gemacht: `offset-and-shell.md` §3.3 und die Beschreibung im Code sagen jetzt, was bewiesen ist und was nicht, mit den Messwerten. Der Test `a_round_between_spline_walls_moves_with_its_rolling_ball` hält an einer kleineren Rundung (Radius 1 mm, Abstand 1 bis 2 mm) fest, dass der Offset an 100 Punkten höchstens 0,0001 mm von der Definition abweicht.

## Die 14 kleineren

### 6. 5098028897, Skizzenlinie außerhalb der kopierten Komponente: behoben, anders als vorgeschlagen
Bestätigt, mit einem schwereren Fall als beschrieben: Hat das Zieldesign zufällig eine Skizze mit derselben Nummer, hätte der Offset sie benutzen können. Die Skizze mitzukopieren wäre ein Sonderweg, denn das tut keine Funktion: `surface.extrude` mit fremder Skizze wird beim Einfügen in ein anderes Design abgelehnt und nennt sie. Der veränderliche Offset verhält sich jetzt genauso. Beim Kopieren im selben Design wird gemeldet, dass die fremde Linie weiter gilt.
Test: `a_changing_offset_along_a_sketch_outside_the_component_says_so` (Engine).

### 7. 5098028907, Trägergerade statt gewählter Kante: behoben
Bestätigt. `edge_way` nimmt die gewählte Kante selbst. Nur wenn es sie nicht mehr gibt, zählt die Gerade, auf der sie lag.
Test: `a_seam_picked_at_its_end_runs_straight_and_the_rim_there_round` (Dokument).

### 8. 5098028919, Werte in der Ansicht an der falschen Fläche: behoben
Bestätigt. Die Anzeige findet die Flächen jetzt über ihre Namen, wie das Feature selbst.
Test: `an_offset_distance_that_changes_is_marked_on_its_named_face` (Engine).

### 9. 5098028945, Hilfetext von `surface.offset`: behoben
Der Text sagt jetzt, dass Ebene, Zylinder und Kegel nur bei gleichmäßiger Änderung entlang einer Richtung exakt bleiben. Reiner Text, kein Test.

### 10. 5098028955, fehlender Betrag im Adaptertest: behoben
Der Test verglich eine Abweichung ohne `.abs()` und hätte zu kleine Radien durchgelassen. Das ist eine Korrektur am Test selbst.

### 11. 5098028970, neue Stützstelle auf belegter Position: behoben
Bestätigt. Eine neue Stelle kommt in die Mitte der größten Lücke. Test wie bei Nummer 3.

### 12. 5098028976, Bogenlänge ungleichmäßiger Kurven: behoben
Bestätigt. Die Länge wird jetzt in Stücken summiert, die so lange halbiert werden, bis zwei Quadraturen übereinstimmen und die Tangente nachweislich in einem engen Kegel bleibt.
Test: `an_uneven_curve_has_its_length_and_its_positions` (Kern), Grenzen aus Sehnenzügen, die im Test aus der Kurvenformel berechnet werden.

### 13. 5098028983, Krümmung nur an fünf Punkten: behoben
Bestätigt. Die Schranken kommen jetzt aus den Bernstein-Koeffizienten und gelten für das ganze Kurvenstück.
Tests: `a_cells_bounds_hold_all_over_it` und `a_centre_of_curvature_between_a_cells_points_is_found`, die Kurve aus dem Hinweis (Kern). In der Gegenprobe (Schranke der Krümmungsänderung auf ein Zehntel gesetzt) scheitert nur der erste. Der zweite besteht auch dort und ist deshalb kein Nachweis für die Korrektur.

### 14. 5098028990, Suche ohne Grenze und Abbruch: behoben
Bestätigt. Die Suche hat eine Obergrenze je Aufruf und je Fläche und fragt in jeder Runde nach dem Abbruch.
Test: `a_search_with_no_end_is_bounded_and_stops` (Kern).

### 15. 5098028992, gemessene Schranke entlang einer Kante: trifft zu, nicht behoben
Der Abstand entlang einer gebogenen Kante ist kein Polynom. Sein Ersatzpolynom wird an Zwischenpunkten gemessen und der Fehler verdoppelt. Code, Dokumentation und PR-Beschreibung sagen das bereits so.

Umfang eines Beweises: den Parameter des nächsten Kurvenpunkts als Polynom q(u,v) ansetzen, den Rest (S − C(q))·C'(q) über Bernstein-Produkte einschließen, daraus mit der schon bewiesenen Schranke 1 − κ·(x − c) ≥ 1/16 den Fehler von q, und für die Bogenlänge ein Polynom mit bewiesenem Fehler. Der Grad des Rests steigt mit dem Kurvengrad schnell an, Laufzeit und Teilung sind neu auszulegen. Geschätzt ein eigenes Modul mit eigenen Tests.

Vorschlag: eigenes Issue "prove the distance along a curved edge". Bis dahin bleibt die ausdrückliche Einschränkung.

### 16. 5098029011, Wert auf der falschen Seite eines geschlossenen Rands: behoben
Bestätigt. Ein Wert wird nur gezeigt, wo der nächste Kantenpunkt wirklich an seiner Position liegt, bei geschlossenen Kanten auch über den Anfang hinweg.
Test: `a_distance_whose_place_is_off_the_faces_is_not_shown` (Kern).

### 17. 5098029018, Streifen dünner als die Toleranz: behoben
Bestätigt. Ein Sprung von mehr als 16 Toleranzen auf höchstens 64 Toleranzen Länge wird abgelehnt und nennt den Wert, statt den Streifen still wegzulassen.
Tests: `a_change_too_narrow_for_a_cut_is_refused` und `a_change_narrower_than_the_tolerance_is_refused` (Kern), dazu die Meldung in `an_offset_distance_that_changes_too_far_is_refused_and_named` (Engine).

### 18. 5098029028, Wiedergabe einer Ablehnung in den Kernfällen: behoben
Bestätigt. Eine Ablehnung ergibt bei der Wiedergabe jetzt null Körper, wie in der Aufzeichnung.
Test: `an_offset_with_no_one_distance_replays_with_no_output` (Kernfälle).

### 19. 5098029040, Issue-Verweis in der Dokumentation: behoben
`solidcraft#40206` ist aus `offset-and-shell.md` entfernt.

## Was lief

Linux x86_64, am Stand der drei Commits. Der dritte verkleinert nur den Rundungstest; danach lief dieser Test noch einmal.

| Prüfung | Ergebnis |
|---|---|
| `solidcore-kernel --lib offset::construction` | 117 bestanden |
| `solidcore-offset --lib` | 632 bestanden, 3 übersprungen |
| `solidcore-ops --lib offset` | 533 bestanden, 1 gescheitert: der neue Rundungstest, der eine andere Fläche verglich als gemeint. Danach nur dieser Test korrigiert und `offset_along` neu: 16 bestanden |
| Kernfälle (`kernel_cases`) und Bereich `surfaces` | 103 bestanden, 3 übersprungen; `surfaces` bestanden |
| `solidcraft-kernel-solidcore --lib surface_offset` | 45 bestanden |
| `solidcraft-smlib --lib` | 548 bestanden, 1 übersprungen |
| `solidcraft-doc --lib` ohne `cost_tests` | 3040 bestanden, 27 übersprungen |
| `solidcraft-engine --lib` | 2191 bestanden, 5 übersprungen, 1 gescheitert: `fillet_fit_taper_closes_to_a_point`, bekannt aus `KNOWN_FAILING_TESTS` |
| `solidcraft-ui-egui --lib offset` | 52 bestanden |
| UI-Szenarien `offset_surface_changing_distance`, `offset_surface_round_edge` | bestanden |
| Clippy `-D warnings` | sauber: drei Kern-Crates mit Tests; App: kernel-api, smlib, kernel-solidcore, kernel, doc, engine, ui-egui ohne Tests |
| Formatierung der geänderten Dateien, `scripts/test-format-pending.sh`, 14 `cargo xtask`-Prüfungen, darunter `layers` und `app-geometry` | bestanden |

Gegenprobe: Die gemeldeten Fehler wurden wieder eingebaut, danach scheiterte zu jeder Korrektur mindestens ein Test. Ausgenommen sind 9 und 19 (reiner Text), 10 (Korrektur am Test selbst) und 11 (mit eingebaut, der gemeinsame Test bricht aber schon am Fehler von 3 ab). Bei 18 und bei den Kernpunkten waren es nachgestellte Fehler, nicht der alte Quelltext.

## Was nicht lief

- `cost_tests` der Dokument-Crate: Ein Lauf der ganzen Suite kam nicht ins Ziel (Zeitgrenze von 15 Minuten), bis dahin ohne Fehlschlag.
- Die Engine- und UI-Testprogramme enthalten nur die Tests der Dateien, die mit dieser Änderung zu tun haben. Das volle Programm passt hier nicht in den Speicher.
- `cargo xtask ci`, der wasm-Bau und die übrigen Bereiche der Kernfälle.
- Neue Bilder: Der Dialog sieht unverändert aus, neu ist nur eine Meldung.

## Sätze der PR-Beschreibung, die sich ändern

1. Change, dritter Punkt, Ende. Bisher: "any other face becomes a B-spline surface whose distance from the exact offset is bounded by the tolerance." Neu:
   > any other face becomes a B-spline surface within the tolerance of the exact offset of the face's own B-spline form.
2. Limits, neu:
   > - A round between spline walls, or another face kept by its definition with a B-spline beside it, is offset from that B-spline. The result can be off the exact offset by more than the tolerance: 0.00011 mm at 5 mm and 0.00045 mm at 20 mm, measured on a 2 mm round. An offset by one distance is not affected.
   > - The new face does not keep a definition or its proved error; it is saved as a plain B-spline surface.
   > - A change of the distance over a stretch thinner than about 64 tolerances is refused, with the value named.
   > - A component whose offset follows a sketch line outside it cannot be pasted into another design; the message names the sketch. That is the same for every feature that uses such a sketch.
3. Rationale, "What is proved and what is measured": bleibt.
4. Validation: neuer Kopf erst nach dem Push, Zahlen aus der Tabelle oben. "Kernel ... 112 passed" und "Engine 2187 passed" sind überholt.
