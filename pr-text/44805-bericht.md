# PR 44805 (#40205): Bericht zu den 13 Review-Hinweisen

Grundlage ist der Kopf des PR-Zweigs `41a229ce7ddfb348de44300975894902f0109892`. Die Commits liegen direkt darauf, `main` ist nicht eingemischt. Sie sind über den Sitzungszweig `claude/blissful-cori-yvm5ob` erreichbar, der PR-Zweig ist nicht angefasst und lässt sich per Fast-Forward darauf setzen.

Fünf Commits, in dieser Reihenfolge:
1. `1ecd90cdd2bbc834674400b86f61f908f1c8fc9e` Rechenkern (720, 729, 730, 738, 714, 742)
2. `4a2d713ec3c3178610a2f775bdc386567372c4e0` Bearbeiten im verschobenen oder gedrehten Bauteil, Zugrichtung der Welt (707, 692)
3. `fa678d63751380104086d052e3dab049f634dd94` Fehlermeldung und gemerkte Zugrichtung (699, 709)
4. `92b6c29c770dfbbf76a2199eab5aad8685573070` Nachtrag zu 2: Vergleich mit den Achsen ohne Skalarprodukt, das `cargo xtask app-geometry` in der App nicht zulässt.
5. `a9977446d8eab611eb678ca476a8192e75fc1284` nur zwei Kommentare zur Genauigkeit der Splines. **Neuer Kopf.**

Neun Hinweise sind behoben, einer (742) ist zum Teil behoben und sonst als Grenze benannt. Drei (680, 685, 711) betreffen auch die Geschwister und sind nicht geändert, dafür gibt es Issue-Texte.

## Punkt 1: Bearbeiten in einem verschobenen oder gedrehten Bauteil

### 5106768707 (Major), Dialog liest gespeicherte Werte als Weltwerte: behoben
Bestätigt. Die Verknüpfung speichert Flächenpunkte und Zugrichtung im System des Bauteils, zu dem die Skizze gehört. Der Dialog las sie als Weltwerte. In einem verschobenen Bauteil fand er keine Fläche mehr, in einem gedrehten war auch die Richtung falsch.

Der Dialog rechnet beides jetzt in die Welt um. Beim Bestätigen kommt derselbe Punkt nach Hin- und Rückrechnung um die letzte Stelle anders an. Der Befehl behält deshalb die gespeicherten Werte, wenn die neuen ihnen bis auf 0,000000001 gleichen. Ohne Änderung bleiben Flächen, Zugrichtung und Kurve damit Bit für Bit gleich.

Tests, beide scheitern am alten Code:
- `an_edit_in_a_moved_or_turned_part_changes_nothing_by_itself` (Oberfläche): verschobenes und zusätzlich um 90° gedrehtes Bauteil, je vier Zugrichtungen, öffnen und OK.
- `an_edit_without_a_change_keeps_what_is_stored` (Engine): fünfmal hintereinander, Bauteil um 37° um eine schräge Achse gedreht.

> Confirmed. The link keeps its points and its pull in the frame of the sketch's component, and the dialog read them as world values. It now maps both to the world first. The command keeps the stored values where the ones it gets are the same but for rounding, so an edit without a change leaves faces, pull and curve as they were to the last bit. Tested in a part that is moved and in one that is turned by 90° as well: `an_edit_in_a_moved_or_turned_part_changes_nothing_by_itself` and `an_edit_without_a_change_keeps_what_is_stored`. Both fail on the code before.

### 5106768692, „Z“, [0, 0, 1] und keine Angabe: behoben
Bestätigt. Nur Zahlen wurden umgerechnet, ein Name oder keine Angabe meinte die Achse des Bauteils. Jetzt ist es immer die Richtung der Welt.
Test: `a_pull_by_name_by_numbers_or_none_is_the_worlds`, scheitert am alten Code.

> Fixed. X, Y, Z, numbers and no pull at all are read as a direction of the world and turned into the sketch's frame. `a_pull_by_name_by_numbers_or_none_is_the_worlds` checks six ways to write Z, and Y, in a moved and in a turned part. It fails on the code before.

## Punkt 2: Rechenkern

Alle vier Fälle sind bestätigt. Die neuen Tests scheitern am alten Rechenkern. Die Erwartungswerte kommen aus geschlossenen Formeln.

### 5106768720, Zugrichtung entlang der Raumdiagonale: behoben
Die Hilfsrichtung neben der Zugrichtung wurde zu null, der Ersatz war falsch, und das Gebiet galt als frei von Kurven. Die Hilfsrichtung kommt jetzt von der Achse, die am weitesten von der Zugrichtung weg liegt, und kann nicht mehr null werden. Gibt es keine, bleibt die Stelle unentschieden.
Test: `a_bowl_along_the_diagonal_has_its_circle`.

> Fixed. The direction beside the pull now comes from the axis the pull has least of, so it can't vanish, and there is no fallback that claims a side. `a_bowl_along_the_diagonal_has_its_circle` (three angles, both senses) fails on the code before.

### 5106768729, Knick in der Fläche: behoben
Eine Fläche mit Knick wird jetzt auf jeder Seite des Knicks für sich durchsucht, wie zwei Flächen, die an einer Kante zusammenstoßen. Springt der Winkel am Knick über den gesuchten hinweg, liegt dort keine Kurve. Das steht so auch in der Beschreibung.
Test: `a_crease_inside_a_face_hides_no_curve`, mit dem Beispiel des Hinweises.

> Fixed. A crease between two patches now parts the search: each side is searched by itself, as two faces are that meet along an edge. Where the angle jumps over the one asked for along the crease, neither side has it, so there is no curve. `a_crease_inside_a_face_hides_no_curve` has your example (both lines, at three angles) and a ridge whose curve lies on the crease and comes once.

### 5106768730, Randkurve ohne Grund: behoben
Ein Rand zählt nicht mehr als Kurve, wenn bewiesen ist, dass er den Winkel nicht erreicht. Eine Ausnahme bleibt absichtlich: Liegt die wahre Kurve näher am Rand als die Toleranz, gibt der Rand sie wieder. Der reine Vorschlag des Hinweises hätte solche Kurven verloren.
Test: `a_side_that_only_comes_near_the_angle_is_no_curve`.

> Fixed, with one difference. A side proved to miss the angle is no curve any more, unless every checked place of it is within the tolerance of the exact curve in space: a curve that runs just outside the side would otherwise be lost. `a_side_that_only_comes_near_the_angle_is_no_curve` has your sheet (no curve), one that bends as little (one line) and one whose curve is 1e-9 outside the side (the side).

### 5106768738, geschlossene Kurve neben einer Kreuzung: behoben
Das Kästchen um eine Kreuzung wird nur noch übernommen, wenn die Krümmung des Winkels überall darin beweist, dass keine geschlossene Kurve darin liegt. Sonst wird es verkleinert, und wenn das nicht reicht, wird die Stelle als unklar gemeldet.

Sehr nah an der Kreuzung lässt sich eine Kurve manchmal nicht auf die Toleranz verfolgen, weil schon die Rundung der Fläche sie verschiebt. Bisher fiel dann die ganze Kurve weg und wurde gemeldet. Jetzt fehlt nur das kurze Stück an der Kreuzung, und gemeldet wird die Kreuzung selbst.
Test: `an_oval_beside_a_crossing_is_found`, mit der Fläche des Hinweises und zwei Größen des Ovals (Radius 0,0008 und 0,0005 mm auf einer 2 mm großen Fläche). Das Oval des Hinweises selbst (Radius 0,0002) ist nicht geprüft.

> Fixed. The box round a crossing is taken only where an enclosure of the second derivatives proves that the sine of the angle bends up along one direction and down along another all over it. A closed curve would need a largest or smallest value inside, so there is none. Otherwise the box is made smaller, and if no box can be proved the place is reported. `an_oval_beside_a_crossing_is_found` has your sheet with two ovals and fails on the code before. A stretch that can't be traced to the tolerance right at the crossing is now left out alone and reported there, not with all of the curve.

## Punkt 3: Genauigkeit der Spline-Kurven

### 5106768742: zum Teil behoben, Rest als Grenze benannt
Der Hinweis stimmt: Der Abstand zur genauen Kurve wird gemessen, nicht über jede ganze Spanne bewiesen. Ein zweiter Punkt darin war ein echter Mangel und ist behoben: Nach dem Angleichen der Stöße wurde nicht mehr gemessen. Jetzt wird jede Spanne danach noch einmal gemessen, und die Einpassung lässt dafür die halbe Toleranz frei.

Ein Beweis je Spanne ist für diesen PR zu groß. Die Kurve liegt nur als Nullstellenmenge auf der Fläche vor. Nötig wären eine Schranke für die Winkelfunktion und ihre Ableitung in einem Schlauch um jede Spanne und eine Schranke für den Abstand der Spanne von der Fläche. Setzt man die Spanne in den Parametern in eine bikubische Fläche ein, entstehen Polynome vom Grad über 30, bei rationalen Flächen noch höhere. Dazu kommt, dass die Bedingung nahe einer Kreuzung ihre Kraft verliert, weil dort die Ableitung null wird.

Die Toleranz ist nicht aufgeweitet. Als Grenze steht es jetzt in den Beschreibungen im Rechenkern, im Hilfetext des Befehls und im PR-Text.

> Partly fixed. The spline is now measured again after its joints are set, and the fit leaves half of the tolerance for them. The rest is right and stays: the distance is measured at five places of each span and not proved between them. A proof needs an enclosure of the angle function and its slope in a tube round each span, on top of one for the distance from the surface; composed with a bicubic patch these are polynomials of a degree over 30, and at a crossing the slope is zero. That is a change of its own. The tolerance is not widened, and the kernel's notes, the command's description and the pull request now say what is measured.

## Punkt 4

### 5106768699, Fehlermeldung bei Abbruch oder abgelehntem Körper: behoben
Bestätigt. Jetzt bleibt der wahre Grund stehen, und „Netzkörper“ steht nur noch bei einem Netzkörper.
Test: `ops_refusal_on_exact_body_surfaces_reason_not_mesh_error`, erweitert. Er prüft den abgelehnten Körper und den Netzkörper; der Abbruch läuft über denselben Weg und ist nicht einzeln geprüft.

> Fixed with `ops_body_result()`. `ops_refusal_on_exact_body_surfaces_reason_not_mesh_error` now covers the draft angle curves too.

### 5106768709, gemerkte Zugrichtung: behoben
Bestätigt.
Test: `a_new_start_has_no_direction_of_an_edited_curve`, scheitert am alten Code.

> Fixed: the stored pull goes with the link when a new dialog takes the last values. `a_new_start_has_no_direction_of_an_edited_curve` fails on the code before.

### 5106768714, Abbruch: behoben
Bestätigt. Das Zerlegen der Fläche, jedes Teilstück und jede Verfeinerung fragen jetzt nach dem Abbruch.
Test: `a_cancelled_call_stops`. Am alten Code lässt er sich nicht übersetzen, weil die Funktionen dort keinen Abbruch kennen.

> Fixed. `Field::new`, the tracing and the spline fit take the `Kernel` and poll, and an interrupted refinement returns the error. `a_cancelled_call_stops` checks all three.

## Punkt 5: gemeinsame Wege mit den Geschwistern

### 5106768680, Fläche über den nächsten Punkt gefunden: trifft zu, nicht geändert
Nachgestellt: Zylinder ⌀20 mm wird ⌀80 mm. Draft Angle Curve und Helix verlieren die Verknüpfung, die Isoparametric Curve springt ohne Meldung auf die Stirnfläche. Include 3D Geometry hält die Fläche, weil dort ihr Name gespeichert ist.

PR 44331 liegt in `tangency-labs/solidcraft` und ist von hier nicht lesbar. Ich habe nichts geändert, weil ein Name je Fläche auch beim Kopieren und Umbenennen mitgeführt werden muss und eine zweite Regel neben 44331 entstünde. Vor dem Anlegen des Issues bitte dort prüfen, ob der Fall schon enthalten ist.
Issue-Text: `pr-text/issue-linked-curve-other-face.md`.

> Right, and it is the rule all links on a picked face share, but for Face links. I could reproduce it with a helix and with an isoparametric curve too. Names for the faces of these links belong in one change for all of them, so I left it out here and wrote it up as an issue.

### 5106768685, Einfügen in ein anderes Dokument: trifft zu, nicht geändert
Nachgestellt mit einer Baugruppe, in der ein Bauteil zweimal sitzt. Draft Angle Curve, Helix und Isoparametric Curve auf der zweiten Platzierung verhindern das Einfügen, auf der ersten nicht. Include 3D Geometry geht auf beiden, weil dort der eigene Name des Körpers gespeichert ist.

Nicht klein: Der Name müsste an zwei Stellen aufgelöst werden, in der Prüfung und beim Umschreiben der Verknüpfungen auf die Kopie. Das betrifft alle Verknüpfungsarten dort.
Issue-Text: `pr-text/issue-paste-second-placement.md`.

> Right, and the helix and the isoparametric curve are refused in the same way. The placed name has to be resolved in the check and again where the links are rewritten, for all kinds of links that share these lines, so I left it out here and wrote it up as an issue.

### 5106768711, Zeitachse kennt den Erzeuger nicht: trifft zu, nicht geändert
Nachgestellt mit Helix und Draft Angle Curve: Auf der zweiten Platzierung fehlt die Abhängigkeit vom Zylinder, auf der ersten ist sie da. Die Zeilen gehören sieben anderen Verknüpfungsarten mit. Eine Änderung verschiebt, wohin sich vorhandene Skizzen in der Zeitachse ziehen lassen, und gehört deshalb nicht in diesen PR.
Issue-Text: `pr-text/issue-timeline-second-placement.md`.

> Right, and a helix on a second placement loses its producer in the same way. The lookup is shared by eight kinds of links and decides how far existing sketches can be moved in the timeline, so I left it out here and wrote it up as an issue.

## Punkt 6: Helix und Offset Curve
Stimmt, nachgestellt mit verschobenem Bauteil: Beide Dialoge öffnen ohne Fläche, und OK verlangt eine. Ohne Verschiebung gehen beide. Hier ist nichts geändert.
Issue-Text: `pr-text/issue-edit-link-moved-part.md`.

## Änderungen am PR-Text
In `pr-text/40205.md` auf dem Sitzungszweig eingearbeitet:
- Change: Genauigkeit der Splines als gemessen beschrieben, ein Satz zum Knick, ein Satz zu Bauteilen, die verschoben oder gedreht sind.
- Rationale: neuer Punkt, warum die Genauigkeit gemessen und nicht bewiesen ist.
- Validation: neuer Kopf, neue Zahlen und die neuen Tests.
- `Fixes #40205` ist geblieben, obwohl der Trim-Punkt offen ist. Wenn das Issue bis #37083 offen bleiben soll, dort „Part of #40205“ schreiben.
- Integration status: der neue Kopf und seine Basis.
- Die Bilder sind unverändert.

## Was lief
Am Stand von Commit 4 (Commit 5 ändert nur Kommentare), alles bestanden, wo nichts anderes steht:
- `solidcore-kernel`, `query::isocline`: 18 Tests. `solidcore-ops`, `draft_curve`: 6 Tests.
- `solidcraft-engine --lib`: 1679, 1 ignoriert.
- `solidcraft-engine --test integration`: 1134 bestanden, 12 gescheitert. 9 davon sind `sheet_3d_first::*` aus `tests/KNOWN_FAILING_TESTS`. Die anderen 3 (`schema::clearance`) brachen ab, weil neben einem laufenden Build weniger als 256 MiB Speicher frei waren. Allein wiederholt bestanden alle 7 Tests dieses Moduls.
- `solidcraft-doc --lib`: 3542, 41 ignoriert.
- `solidcraft-kernel-solidcore`, Filter `draft`, `trim`, `split`, `ops_refusal`: 25, 179, 119 und 2.
- `solidcraft-ui-egui --lib`: 1448, 1 ignoriert, und Szenarien: 229, 1 ignoriert, beide vor Commit 4. Danach noch einmal alle Tests mit `dialogs` im Namen: 519.
- Clippy `--all-targets -- -D warnings`: `solidcore-kernel`, `solidcraft-kernel-solidcore`, `solidcraft-doc`, `solidcraft-engine`, `solidcraft-ui-egui`.
- `cargo xtask` `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `raw-files`, `lists`, `assets`, `icons`, `ui-containers`, `ui-modules`, `ui-text-ids`, `package-includes`, `shared`, `skills`, `licences --check`, `fmt --check`, `i18n --check` und `scripts/test-format-pending.sh`.

Die Tests der App-Pakete sind eine Auswahl: Module ohne Bezug zur Änderung waren beim Bauen ausgeblendet. Clippy hat den ganzen Testcode übersetzt.

## Was nicht lief
- Die vollständigen Testläufe der App-Pakete und `cargo xtask ci`.
- Der Bau für den Browser (`cargo xtask wasm`).
- Nachstellen auf v0.78.0 und auf dem aktuellen `main` von `tangency-labs`. Beides ist von hier nicht lesbar. Die Punkte 5 und 6 sind am PR-Stand über `main` 838ec51f49 nachgestellt, der die betroffenen Zeilen der Geschwister nicht ändert.
- Neue Bilder: Am Aussehen hat sich nichts geändert.

Neue Oberflächentexte gibt es nicht, nur der englische Hilfetext des Befehls ist geändert. `crates/ui-kit` ist nicht berührt, die Galerie musste nicht gebaut werden.
