# Zeichenprüfung SolidCraft: Minus und technische Zeichen

Geprüfter Stand: `main` von `tangency-labs/solidcraft`, Commit `47d91ba1d84e0b78e2f288ce1e6621805e85f92a` vom 25.12.2026 (Merge #37553), Cargo-Version 0.72.0. Zum Vergleich: Ausgabe 0.72.0 ist `e7595a003e`. Zwischen beiden Ständen hat sich in `crates`, `apps` und `assets/locales` keine Zeile mit `−` geändert, außer in Kommentaren. Die Befunde gelten daher auch für die installierte 0.72.0.

Vorgehen: Jede genannte Stelle im Code nachgelesen, nicht nur per Suche gefunden. Ob eine Zahl negativ werden kann, ist aus dem Code hergeleitet. Zusätzlich habe ich `solidcraft-cli` aus diesem Stand gebaut und die Skripte in `beispiele/` laufen lassen. Im Fenster nachgestellt habe ich nichts, das ist Sache der Projektzentrale. Zeilen mit „(unsicher)“ sind nicht bis zum Ende verfolgt. Was die Skripte ausgeben, steht in `beispiele/README.md`. Die Suche nach vorhandenen Issues war hier nicht möglich, der Zugriff reicht nur bis zum Fork.

Pfade sind gekürzt: `ui-egui/` steht für `crates/ui-egui/src/`, `ui-kit/` für `crates/ui-kit/src/`, `engine/` für `crates/engine/src/`, `doc/` für `crates/doc/src/`. Alle anderen Pfade beginnen unter `crates/`.

## 1. Fazit

1. **SolidCraft zeigt fast überall `-` statt `−`.** Gefunden: 75 Zeilen reine Anzeige (86 Codestellen), 102 Zeilen Eingabefelder (140 Codestellen), 83 Zeilen Meldungen im Fenster (296 Codestellen), dazu 13 Meldungen, die nur Programme sehen. Richtig ist es heute nur an wenigen Stellen: Abmaße auf der Zeichnung, Farbskala der Schrägenanalyse, Achsen in der Statuszeile, einzelne Katalogtexte.
2. **Am auffälligsten ist die Mischung.** Auf derselben Zeichnung steht `-80.00` neben `30.00 +0.20/−0.05`. In der Skizze steht dasselbe Abmaß als `+0.1/-0.05`. Welches Minus ein Zeichnungsmaß bekommt, hängt heute vom Zeichnungsprofil ab: Vorgabe (ISO mit Dezimalpunkt) `-80.00`, ISO 129-1 mit Komma `−80,00`, ASME in mm `−80`, ASME in Zoll `-3.15`. Alle vier mit dem Skript bestätigt, Bild in `beispiele/03-blatt-pdf.png`. Das ist keine Regel, sondern ein Nebeneffekt von `rounded_as_asked` (`doc/drawing/dimension.rs:141`). Umstellen lässt sich das Profil nur per Befehl oder Vorlage, im Fenster habe ich dafür nichts gefunden.
3. **Die Eingabe muss zuerst kommen.** Formeln nehmen `−` schon an. 18 Einträge in der Tabelle 3.1 lehnen es ab oder lesen es falsch, 7 Bedienhilfen (Pfeiltasten, Ziehen an der Beschriftung) fallen bei `−` aus. Wer erst die Anzeige umstellt, sperrt in der Zeichnung den Knopf OK, weil das Feld seinen eigenen Text nicht mehr lesen kann.
4. **Es braucht keine 177 Einzeländerungen.** Felder behalten `-` im Puffer und malen nur `−`. Das geht an fünf Stellen im UI-Kit. Für reine Anzeigen reicht ein kleiner Helfer in `crates/display-units`, für Meldungen eine Umwandlung am Ausgang zum Fenster. Gespeichert, gesendet und kopiert wird weiter `-`.
5. **Das größte Risiko ist Text, der Geometrie wird** (`text_params.rs`): Dort würde ein anderes Zeichen bestehende Designs beim Öffnen verändern. Empfehlung: nicht anfassen.

| Zeichen | Fundstellen |
|---|---|
| Minus, Anzeige | 75 Zeilen, 86 Codestellen, dazu 4 bei Zeichnung und Skizzentoleranz (Abschnitt 2.2) |
| Minus, Eingabefelder | 102 Zeilen, 140 Codestellen |
| Minus, Meldungen | 83 Zeilen im Fenster, 13 nur über API oder MCP |
| Minus in Katalogen | 37 Texte (3 Schlüssel und ihre Übersetzungen) |
| Minus, Eingabe `−` falsch behandelt | 18 Einträge abgelehnt oder falsch gelesen, 7 Bedienhilfen |
| `-0` oder `-0.00` möglich | rund 20 Stellen, eine davon sicher sichtbar (`doc/sheet_hardware.rs:33`) |
| `deg` statt `°` | 25 Formatstellen im Fenster, 8 Meldungen, eine Taste |
| `x` statt `×` | 14 Codestellen, 2 Katalogtexte (es) |
| `...` statt `…` | 14 englische Texte, 373 über alle Sprachen, 14 Codestellen |
| `+/-` und `+-` statt `±` | 14 Codestellen, 2 Katalogtexte (vi) |
| `mm2`, `mm3`, `g/cm3` | 4 Codestellen, 1 Katalogtext (zh-TW) |
| `N m` statt `N·m` | 1 Codestelle mit drei Einheiten |
| `<=`, `>=`, `!=` | 8 Codestellen, Kataloge keine |
| `1.17e-5` statt `1.17 × 10⁻⁵` | 4 Codestellen |
| `"` statt `″` | 2 Texte (`0.1"`, `0.5"`) |
| Leeres Kästchen möglich | `ⓘ` an 2 Stellen sicher, `⌥` an einer möglich |

## 2. Minus in der Anzeige

„Feld“ heißt: Der Text steht in einem Eingabefeld und wird wieder gelesen. „soll“ beschreibt, was der Nutzer sieht. Im Puffer des Felds bleibt `-`. Steht in „soll“ ein `°` statt `deg`, gehört dieser Teil zu Issue 04.

### 2.1 Die gemeinsamen Helfer

Diese wenigen Funktionen erzeugen den größten Teil der Fundstellen:

| Funktion | Aufrufer | Folge für die Umsetzung |
|---|---|---|
| `ui-egui/prefs.rs:3040 show_mm`, 3060, 3075, 3084 | rund 60 im Produktcode | nur Anzeige, einmal ändern |
| `doc/display_units.rs:40 length_number`, `:46 format_length` | 20 | speist auch Felder (`length_input.rs:177`, `hole_refs.rs`, `dim_view/window.rs:324`). Nicht ändern |
| `crates/display-units/src/lib.rs:35, 41` | keiner | Doppel des vorigen. Keine Crate hängt heute an `display-units`. Richtiger Ort für den neuen Helfer, weil jede Crate sie nutzen darf (`xtask/src/layers.rs:129`) |
| `ui-egui/length_input.rs:135, 169, 183, 194` und `canvas.rs:1231-1251` | alle Griffe und viele Dialoge | schreiben Feldtext, der gesendet und gespeichert wird. Nicht ändern |
| `ui-egui/dialogs.rs:10442 shown_expr` | alle Dialoge beim Bearbeiten | wie oben |
| `ui-egui/params_dialog.rs:505 show_value` | Parameterfenster | nur Anzeige, immer vier Stellen und `deg` |
| `doc/eval.rs:2002-2013 show_mm`, `show_at` | Meldungen des Modells | Text steht auch in JSON. Nicht ändern |
| `doc/display_units.rs:322, 662` (`format_number`, `decimal_text`) | Zeichnung, Toleranzen | schreiben schon `−` und unterdrücken `-0`. Vorbild |

### 2.2 Zeichnung, Maßtoleranz, PMI

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `doc/drawing/dimension.rs:141-151 rounded_as_asked` | Anzeige | `-20.00` beim Vorgabeprofil `iso_decimal_point` und bei `asme_y14_5` in Zoll, `−20,00` bei `iso_129_1`, `−20` bei `asme_y14_5` in mm | immer `−` | Koordinatenmaß, dessen Ziel vor dem Ursprung liegt. Dafür gibt es in der Zeichnung kein Werkzeug, nur `drawing.dimension.add` mit `ordinate` (Skript, MCP, Assistent) | mittel |
| `doc/drawing/length_format.rs:59 fractional_inches` | Anzeige | `-3 1/8` | `−3 1/8` | dasselbe in Zoll mit Brüchen, im Lauf bestätigt | gering |
| `sketch/src/tolerance.rs:125-147 suffix` | Anzeige | `25 +0.1/-0.05`, Grenzmaße `(20.1/-0.1)` | `25 +0.1/−0.05` | Skizzenmaß mit ungleichen Abmaßen, in der Skizze, in der 3D-Ansicht und im Browser (`ui-egui/browser.rs:6558`) | hoch |
| `ui-egui/drawing_workspace/panels.rs:1038` | Anzeige | `-20.00`, ohne Einheit | `−20.00` | Zeichnung, Bedienfeld Maß: Liste der Maße auf dem Blatt, wenn ein Koordinatenmaß darunter ist (unsicher) | gering |
| `engine/cmd/annotation.rs:809-823 dimension_text` | JSON | `"text": "25 +0.1/-0.05"` | folgt `suffix`. Zahl und Toleranz müssen dasselbe Zeichen haben | `annotation.list` | gering |

Richtig sind dort heute schon: Abmaße der Zeichnung (`20 +0.20/−0.05`), `±`, `⌀`, `S⌀`, `SR`, `R`, `°`, Senkungen `⌴ ⌵`, Tiefe `↧`, Anzahl `4×`. Negative Zahlen können in Bohrungsangaben, Schweißangaben, Oberflächenangaben, Form- und Lagetoleranzen, Stücklisten und Schriftfeldern nach dem Code nicht vorkommen, dort sind nur Werte ab 0 erlaubt. Der Winkel einer gedrehten Ansicht wird auf 0° bis 360° gebracht (`doc/drawing/view.rs:674`). Eine Drehung um −45° liest im Lauf `VIEW A 315°`, also auch dort kein Fund.

Die Rahmen der Form- und Lagetoleranzen und die Oberflächenzeichen werden als Linien gezeichnet (`geom/src/gdt.rs`, `geom/src/surface_texture.rs`), nicht als Schriftzeichen. Sie können kein leeres Kästchen ergeben. Der Browser schreibt `(M) (L) (P)` mit Absicht statt `Ⓜ Ⓛ Ⓟ` (`ui-egui/model_annotations.rs:793`).

Nicht im Code vorhanden sind Bogenlänge, Neigung und Konizität als Zeichen. `□` kennt `doc/tolerance.rs`, eine Stelle, die es setzt, habe ich nicht gefunden. Das sind fehlende Funktionen, keine Zeichenfehler.

### 2.3 Gemeinsame Helfer und Felder (31 Zeilen)

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `ui-egui/canvas.rs:1231` | Feld | `-12.50 mm` (`-0.00 mm`, wenn das Ziehen knapp unter 0 rastet) | `−12.50 mm` | Längenpfeil in der Ansicht ziehen (Extrusion, Versatzebene, Schnitt, Muster) | hoch |
| `ui-egui/canvas.rs:1238` | Feld | `-192.76 mm` | `−192.76 mm` | Pfeil am Dreibein von Verschieben, Skizzenelemente verschieben oder Fläche transformieren ziehen | hoch |
| `ui-egui/canvas.rs:1251` | Feld | `-7.5 mm` | `−7.5 mm` | Längenpfeil mit gehaltener Taste für freies Ziehen bewegen | hoch |
| `ui-egui/length_input.rs:135` | Feld | `-12.345 mm` | `−12.345 mm` | Dialogfelder, die aus dem Modell gefüllt werden: Gelenk bewegen, Verschieben, Gelenkversatz, Bewegungsstudie | hoch |
| `ui-egui/length_input.rs:169` | Feld | `-12.50 mm`, `-0.00 mm` möglich | `−12.50 mm`, `0.00 mm` | Jedes gerastete Ziehen eines Pfeils in der Ansicht | hoch |
| `ui-egui/length_input.rs:183` | Feld | `-3 mm` | `−3 mm` | Bohrung bearbeiten (Abstände), Tooltip der Achse, Vorgabewerte | mittel |
| `ui-egui/length_input.rs:194` | Feld | `-2.8 mm` | `−2.8 mm` | Berechnete Versätze, die ein Feld unverändert übernimmt | mittel |
| `ui-egui/length_input.rs:226` | Feld | `-10 mm` | `−10 mm` | Zylinder oder Kugel: von Durchmesser auf Radius umschalten, wenn eine negative Zahl im Feld steht | gering |
| `ui-egui/prefs.rs:3040` | Anzeige | `-25.00 mm`, `-0.00 mm` | `−25.00 mm`, `0.00 mm` | Messen, Skizzenkoordinaten, Gelenkgrenzen und rund 50 weitere Stellen | hoch |
| `ui-egui/prefs.rs:3060` | Anzeige | `-0.984 in` | `−0.984 in` | Messen mit zweiter Einheit | mittel |
| `ui-egui/prefs.rs:3075` | Anzeige | `-25.00 mm [-0.984 in]` | `−25.00 mm [−0.984 in]` | Messen mit zweiter Einheit, Position eines Punkts | hoch |
| `ui-egui/prefs.rs:3084` | Anzeige | `-12.50` | `−12.50` | Eigenschaften: Schwerpunkt und Position, Wertefelder der Skizze | hoch |
| `ui-egui/canvas.rs:1888,1928` | Feld | `-15.00 mm` | `−15.00 mm` | Extrusion, Versatzebene, Flächen versetzen, Schnitt: Pfeil durch die Basis auf die andere Seite ziehen | hoch |
| `ui-egui/canvas.rs:2832` | Feld | `-10.00 mm` | `−10.00 mm` | Extrusion: Punkt an der Pfeilbasis zur falschen Seite ziehen | gering |
| `ui-egui/canvas.rs:3707` | Feld | `-20.00 mm` | `−20.00 mm` | Extrusion, Versatzebene, Verschieben, Muster: Pfeil über null ziehen | hoch |
| `ui-egui/canvas.rs:1196` | Feld | `-45 deg` | `−45°` | Skizzenelemente verschieben: Ring im Uhrzeigersinn drehen | hoch |
| `ui-egui/canvas.rs:1185` | Feld | `-12.5 mm` | `−12.5 mm` | Skizzenelemente verschieben: X- oder Y-Pfeil zur negativen Seite ziehen | hoch |
| `ui-egui/canvas.rs:4435-4436` | Feld | `-5°` | `−5°` | Extrusion: Griff für die Formschräge nach innen ziehen | hoch |
| `ui-egui/canvas.rs:4627` | Anzeige | `Sweep -120.0°` | `Sweep −120.0°` | Rotation bis zu einem Objekt auf der anderen Seite | mittel |
| `ui-egui/canvas.rs:5096-5097` | Feld | `-45 deg` | `−45°` | Rotation, Träger drehen, Verschieben um eine Achse: runden Griff rückwärts ziehen | hoch |
| `ui-egui/canvas.rs:977` | Anzeige | `-30°` | `−30°` | Schnittanalyse: Ring für X- oder Y-Winkel im Uhrzeigersinn drehen | mittel |
| `ui-kit/value_focus.rs:86` | Feld | `-45°`, `-12.5 mm` | `−45°`, `−12.5 mm` | Alle einfachen Zahlen- und Winkelfelder: DXF, SVG und Flügelprofil einfügen, Referenzbild, Schnittkarte, Render-Kamera, Plugin-Formulare | hoch |
| `ui-kit/fields.rs:3274-3285` | Feld | `-12.50 mm` | `−12.50 mm` | Referenzbild (Mitte X und Y), Kalibrierpunkte, Schnittkarte (Abstand) | hoch |
| `ui-egui/value_step.rs:294-318` | Feld | schaltet `-10 mm` | muss auch schalten: `−10 mm` | Pfeiltasten, Mausrad oder Schrittpfeile in jedem Wertfeld | hoch |
| `ui-egui/value_step.rs:344-353` | Feld | `-1 mm` | `−1 mm` | Wertfeld unter null schalten | hoch |
| `ui-kit/fields.rs:2734` | Feld | `-45°`; `-0.10`; `-1.5 EV` | `−45°`; `−0.10`; `−1.5 EV` | Jeder Schieber mit negativem Bereich, zum Beispiel Drehung und Belichtung beim Rendern | hoch |
| `ui-kit/fields.rs:3093-3102` | Feld | -1.500e6 ; mit Fokus `-1500000` | `−1.500 × 10⁶`; `−1500000` | Licht beim Rendern mit sehr großen Koordinaten | gering |
| `ui-kit/fields.rs:464-474` | Feld | `-5 mm` | `−5 mm` | Beschriftung eines Formelfelds seitlich unter null ziehen | hoch |
| `ui-kit/fields.rs:393-429` | Feld | `-1`; `n - 1` | `−1`; `n − 1` | Schrittknöpfe eines Zähl- oder Formelfelds | gering |
| `ui-kit/intent/values.rs:26-28` | Feld | `-12`; `-45` | `−12`; `−45` | Zahlenzeilen aus dem Absichtsmodell, wenn sie den Fokus bekommen | mittel |
| `ui-kit/number_pad.rs:34` | Feld | `deg` | `°` | Zahlenfeld auf dem Bildschirm: Taste `deg` | gering |

### 2.4 Messen, Eigenschaften, Analysen, Statuszeile, Verlauf (20 Zeilen)

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `ui-egui/browser_canvas.rs:840,841,852,898,900,914` | Feld | `-12.50 mm`, `-45°` | `−12.50 mm`, `−45°` | Browser: Doppelklick auf ein Referenzbild | hoch |
| `ui-egui/design_properties.rs:562` | Anzeige | `-1234.5` | `−1234.5` | Eigenschaften: Trägheitstensor, Deviationsmomente | hoch |
| `ui-egui/design_properties.rs:570` | Anzeige | `-0.7071` | `−0.7071` | Eigenschaften: Hauptachsen | mittel |
| `ui-egui/design_properties.rs:730` | Anzeige | `(-12.50, 0.00, 5.00) mm`, `-0.00` möglich | `(−12.50, 0.00, 5.00) mm` | Eigenschaften: Schwerpunkt links oder unterhalb des Ursprungs | hoch |
| `ui-egui/design_properties.rs:756` | Anzeige | `-3200.0` | `−3200.0` | Eigenschaften: statisches Moment | mittel |
| `ui-egui/design_properties.rs:879` | Anzeige | `(-120.00, 0.00, 0.00) mm` | `(−120.00, 0.00, 0.00) mm` | Eigenschaften einer eingefügten Komponente: Position | hoch |
| `ui-egui/design_properties.rs:885-886` | Anzeige | `-0.7071` | `−0.7071` | Eigenschaften einer gedrehten Komponente: Achse und Winkel | mittel |
| `ui-egui/quick_measure.rs:280,284,290` | Anzeige | `-25.00 mm, 10.00 mm, 0.00 mm`, `-0.00 mm` möglich | `−25.00 mm, 10.00 mm, 0.00 mm` | Punkt, Ebene oder Rundfläche wählen: Schnellmessung und Messen | hoch |
| `ui-egui/quick_measure.rs:286,292` | Anzeige | `Normal  0.00 mm, 0.00 mm, -1.00 mm`, `Direction  -1.00 mm, …` | `Normal  0.00, 0.00, −1.00` | Benannte Ebene oder Achse wählen: Schnellmessung und Messen. Nebenbefund: Der Einheitsvektor erscheint als Länge in mm | mittel |
| `ui-egui/snap_wake.rs:469-471` | Anzeige | `(-12.50, 0.00, -0.00) mm` | `(−12.50, 0.00, 0.00) mm` | Dialoge: Zeile eines gewählten Punkts | hoch |
| `ui-egui/timeline_2d/assembly.rs:86` | Anzeige | `[-90.0 deg, 90.0 deg]`, `[-20 mm, 20 mm]` | `[−90.0°, 90.0°]` | Zeitleiste der Baugruppe: Gelenk mit Grenzen | mittel |
| `ui-egui/view_angles.rs:48-62` | Anzeige | `Pitch -30.0°` | `Pitch −30.0°` | Blickwinkel-Anzeige in der Ecke der Ansicht und ihre Karte | mittel |
| `ui-egui/browser/range_track.rs:495` | Anzeige | `-10`, `-0` oder `-0.0` möglich | `−10`, `0` | Browser: Farb- oder Filterbereich einer Punktwolke | mittel |
| `ui-egui/surface_types_view.rs:182-186,249` | Anzeige | `u -3.1416 to 3.1416` | `u −3.1416 to 3.1416` | Ansicht der Flächentypen: Zeiger auf eine Fläche halten (Parameterbereich) | gering |
| `ui-egui/surface_types_view.rs:245` | Anzeige | `1.0e-6 mm` | `1.0e−6 mm` oder `1.0 × 10⁻⁶ mm` | Ansicht der Flächentypen: Zeiger auf eine Fläche halten (Toleranz) | gering |
| `ui-egui/timeline.rs:1080-1081` | Anzeige | `… -3.5 mm …` | `… −3.5 mm …` | Verlauf: Zeiger auf eine Bohrung halten, deren Anfang verschoben wurde (unsicher) | gering |
| `ui-egui/viewport_status.rs:71,73` | Anzeige | `Z · -20.00 mm · -15° / 30°` | `Z · −20.00 mm · −15° / 30°` | Schnittanalyse unterhalb des Ursprungs oder gedreht: Statuszeile der Ansicht | hoch |
| `ui-egui/viewport_status.rs:136` | Anzeige | `(-0.71, 0.00, 0.71)` | `(−0.71, 0.00, 0.71)` | Formschräge oder Zugänglichkeit mit schräger Richtung: Statuszeile. Dieselbe Funktion schreibt Achsen schon als `−X` | mittel |
| `ui-egui/viewport_details.rs:31-38` | Anzeige | `(-0.707, 0.707, 0)` | `(−0.707, 0.707, 0)` | Dieselben Analysen: Detailkarte | mittel |
| `ui-egui/viewport.rs:9602` | Anzeige | `Pull direction (-0.71, 0.00, 0.71)` | `(−0.71, 0.00, 0.71)` | Formschräge, Überhang, Zugänglichkeit: Farbskala. Die Zeilen der Skala nutzen schon `−`, die Richtung darüber nicht | mittel |

### 2.5 Skizze, Maße am Modell und Text (22 Zeilen)

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `ui-egui/dialogs_offset_curve.rs:117` | Feld | `-2 mm` | `−2 mm` | Versetzte Flächenkurve in einer Skizze bearbeiten (unsicher) | gering |
| `ui-egui/dim_view.rs:2524-2554` | Anzeige | `-45.0°`, `fx: -12.50 mm`, `(-45.0°)` | `−45.0°`, `fx: −12.50 mm`, `(−45.0°)` | Skizze: Linienwinkel, Bogenwinkel, Versatzabstand oder Musterabstand mit negativem Wert | hoch |
| `ui-egui/dim_view.rs:3017-3024` | Feld | liest `-3` | muss auch gelten: `−3` | Maßfeld der Skizze: anderes Maß anklicken, während `−3` im Feld steht | mittel |
| `ui-egui/sketch_dims.rs:635-649` | Feld | `-45.0 deg`, `-12.50`, `-0.0 deg` möglich | `−45.0°`, `−12.50`, `0.0°` | Skizze: Linie nach unten zeichnen (Winkel), Mittelpunktbogen im Uhrzeigersinn, Hilfslinie mit Versatz | hoch |
| `ui-egui/sketch_dims.rs:1192` | Anzeige | `-12.50 mm` | `−12.50 mm` | Skizzenwerkzeuge: graue Koordinate neben den Wertfeldern | mittel |
| `ui-egui/sketch_dims.rs:858` | Anzeige | `Sweep must lie strictly between -360 and 360 degrees, …` | `… between −360° and 360° …` | Mittelpunktbogen: 400 als Bogenwinkel eingeben | gering |
| `ui-egui/sketch_cursor_readout.rs:32` | Anzeige | `-12.50 mm, 8.00 mm`, `-0.00 mm` möglich | `−12.50 mm, 8.00 mm` | Skizze: Koordinaten am Zeiger, links oder unterhalb des Ursprungs | hoch |
| `ui-egui/sketch3d.rs:969` | Anzeige | `-12.50 mm, 0.00 mm, 5.00 mm` | `−12.50 mm, 0.00 mm, 5.00 mm` | 3D-Skizze: Koordinaten am Zeiger | hoch |
| `ui-egui/sketch3d.rs:1096-1098` | Anzeige | `… at -12.50 mm, 0.00 mm, 5.00 mm: drag …` | `… at −12.50 mm, …` | 3D-Skizze: Punkt wählen | mittel |
| `ui-egui/sketch_modify_ui.rs:604,609` | Feld | `-20 mm`, `-90 deg` | `−20 mm`, `−90°` | Skizzenmuster mit negativem Abstand oder Winkel bearbeiten | mittel |
| `ui-egui/sketch_modify_ui.rs:1309-1312` | Feld | `-40 mm` | `−40 mm` | Skizzenelemente von Punkt zu Punkt nach links oder unten verschieben | hoch |
| `ui-egui/sketch_move_ui.rs:105` | Feld | `-12.5 mm` | `−12.5 mm` | Verschieben in der 3D-Skizze: Abstände nach dem Ziehen | hoch |
| `ui-egui/sketch_move_ui.rs:483` | Feld | `-30.000000000000 deg`, `-0.000000000000 deg` möglich | `−30°` | Verschieben in der 3D-Skizze: Ring drehen (12 Nachkommastellen) | mittel |
| `ui-egui/sketch_transform_ui.rs:25-29,152-155` | Feld | `-12.5 mm`, `-30 deg` | `−12.5 mm`, `−30°` | Transformationsrahmen der Skizze nach links oder unten ziehen oder drehen | hoch |
| `ui-egui/sketch_text.rs:265-270,303-305` | Feld | `-12.5 mm`, `-15 deg`, `-0.5` | `−12.5 mm`, `−15°`, `−0.5` | Skizzentext bearbeiten: X, Y, Winkel, Laufweite | hoch |
| `ui-egui/sketch_text_handles.rs:332` | Anzeige | `-15.0°` | `−15.0°` | Skizzentext mit dem runden Griff im Uhrzeigersinn drehen | mittel |
| `ui-egui/sketch_tools.rs:276-279` | Anzeige | `Center of mass (-12.50, 0.00, 5.00) mm` | `Center of mass (−12.50, 0.00, 5.00) mm` | Schwerpunktmarke in der Ansicht | hoch |
| `ui-egui/feature_dims.rs:303-317` | Anzeige | `-10.00 mm`, `-5.0°` | `−10.00 mm`, `−5.0°` | Maße eines Features in der Ansicht bearbeiten (Tiefe, Schräge) | hoch |
| `ui-egui/dialogs_helix.rs:158` | Feld | liest `-30 deg` | muss auch gelten: `−30°` | Wendel in der 3D-Skizze: Anfangs- oder Endwinkel | gering |
| `ui-egui/dialogs_helix.rs:245` | Feld | `-30 deg` | `−30°` | Wendel mit negativem Anfangs- oder Endwinkel bearbeiten | mittel |
| `doc/text_params.rs:319-356` | Anzeige | `STRIP-5 mm` aus `'STRIP' + k` mit k = `-5 mm` | bleibt vorerst, siehe 4.3 | Parameterliste: Textparameter aus einer negativen Zahl | gering |
| `ui-egui/sketch_modify_ui.rs:600` | Feld | `-5 mm` | −5 mm (gesendet wird `-`) | Skizzenmuster: Abstand (unsicher) | mittel |

### 2.6 Parameter und Formeln (5 Zeilen)

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `ui-egui/params_dialog.rs:505-510` | Anzeige | `-12.5000 mm`, `-45.0000 deg` | `−12.5000 mm`, `−45.0000°` | Parameterfenster: Spalte Wert (immer vier Stellen) | hoch |
| `ui-egui/params_dialog.rs:783-795` | Anzeige | `-12.5000 mm` | `−12.5000 mm` | Parameterfenster: Ergebnis während der Eingabe | hoch |
| `ui-egui/params_dialog.rs:335` | Anzeige | `-45 deg`, `-12.5 mm` | `−45°`, `−12.5 mm` | Parameterfenster: Zeilen von Referenzmaßen, Tooltip eines Referenzmaßes | mittel |
| `ui-egui/params_named.rs:1309-1323` | Feld | `-12.5` | `−12.5` | Schmales Parameterfenster: Schieber unter einem Favoriten | gering |
| `doc/params.rs:717-742` | Anzeige | `-5 mm` | `−5 mm` | Parameterfenster: Zeile eines Referenzmaßes, das negativ misst (unsicher) | gering |

### 2.7 Dialoge und Griffe der Modellierung (53 Zeilen)

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `ui-egui/dialogs_insert_drawing.rs:485` | Feld | `-25 mm`, `-90°` | `−25 mm`, `−90°` | DXF oder SVG links oder unterhalb des Ursprungs einfügen | hoch |
| `ui-egui/dialogs_insert_airfoil.rs:51,54,55,56` | Feld | `-10 mm`, `-5°` | `−10 mm`, `−5°` | Flügelprofil einfügen: X, Y, Winkel | mittel |
| `ui-egui/dialogs_surface.rs:950,952` | Feld | `-0.5` | `−0.5` | Flächenübergang: Wölbung am Anfang und Ende (erlaubt ab −0.9) | gering |
| `ui-egui/dialogs_dense.rs:2637` | Anzeige | `-12.50, 0.00, -0.00` | `−12.50, 0.00, 0.00` | Quader, Zylinder, Kugel: Zeile Position nach dem Setzen | mittel |
| `ui-egui/dialogs.rs:6177` | Anzeige | `(-12.50, 4.00) mm` | `(−12.50, 4.00) mm` | Skizzendialoge: Zeile eines gewählten Skizzenpunkts | hoch |
| `ui-egui/dialogs.rs:6434-6444` | Anzeige | `-12 mm, 0 mm, 0 mm` und `0, 0, -1` | `−12 mm, 0 mm, 0 mm` und `0, 0, −1` | Rotation oder Muster bearbeiten, dessen Achse als Zahlen gespeichert ist: Tooltip der Zeile Achse | gering |
| `ui-egui/dialogs.rs:7141-7143` | Anzeige | `… -12.5 mm, 0 mm, 3 mm` | `… −12.5 mm, 0 mm, 3 mm` | Verrundung oder Fase bearbeiten, deren Kante es nicht mehr gibt | gering |
| `ui-egui/dialogs.rs:7524-7527` | Anzeige | `Can't draft one face at -5°.` | `Can't draft one face at −5°.` | Formschräge mit negativem Winkel, den eine Fläche ablehnt (unsicher) | gering |
| `ui-egui/dialogs.rs:10442` | Feld | `-2 mm`, `-5 deg` (gespeichert `-2`, `-5`) | `−2 mm`, `−5°` | Beliebiges Feature mit negativem Wert bearbeiten | hoch |
| `ui-egui/dialogs.rs:11291-11293` | Feld | `-30 deg` | `−30°` | Schnittanalyse: Winkelring ziehen | mittel |
| `ui-egui/dialogs.rs:11304-11306` | Feld | `-12.5 mm` | `−12.5 mm` | Schnittanalyse mit Abstand: Ring drehen | mittel |
| `ui-egui/dialogs.rs:11331` | Feld | `-25 mm`, `-0.30000000000000004 mm` möglich | `−25 mm` | Schnittanalyse: bestehenden Schnitt bearbeiten | mittel |
| `ui-egui/dialogs_move.rs:1424-1429` | Feld | `-12.5 mm` | `−12.5 mm` | Verschieben: X, Y, Z nach Wechsel des Drehpunkts, Verschieben bearbeiten | hoch |
| `ui-egui/dialogs_move.rs:1479-1483` | Feld | `-30 deg` | `−30°` | Verschieben: Drehring im Uhrzeigersinn ziehen | hoch |
| `ui-egui/dialogs_move.rs:2119-2148` | Feld | `-20.00 mm` | `−20.00 mm` | Verschieben: Pfeil zur negativen Seite ziehen | hoch |
| `ui-egui/dialogs_transform_face.rs:61` | Feld | `-12.5 mm`, `-0.30000000000000004 mm` möglich | `−12.5 mm` | Fläche transformieren: Drehpunkt wählen | mittel |
| `ui-egui/dialogs_transform_face.rs:211,213,222` | Feld | `-20.00 mm` | `−20.00 mm` | Fläche transformieren: Pfeil zur negativen Seite ziehen | hoch |
| `ui-egui/dialogs_transform_face.rs:245` | Feld | `-0.7071067811865476` | `−0.7071` | Fläche transformieren: zweiten Ring nach einer ersten Drehung ziehen | gering |
| `ui-egui/dialogs_transform_face.rs:249` | Feld | `-30 deg` | `−30°` | Fläche transformieren: Drehring im Uhrzeigersinn ziehen | mittel |
| `ui-egui/dialogs_frame.rs:1599,1613` | Feld | `-21.3 mm` | `−21.3 mm` | Rahmenträger: Versatz A und B vom Anker | hoch |
| `ui-egui/dialogs_frame.rs:91` | Anzeige | `-Z`, `-Y`, `-X` | `−Z`, `−Y`, `−X` | Rahmenträger: Auswahl der Oben-Richtung (Bindestrich fest im Text) | hoch |
| `ui-egui/dialogs_plastic.rs:311` | Feld | `-1 mm` | `−1 mm` | Felder der Kunststoffregel (unsicher) | gering |
| `ui-egui/dialogs_weld.rs:1617` | Anzeige | `-12.5, 0.0, 30.0` | `−12.5, 0.0, 30.0` | Schweißfenster: gewählter Eckpunkt | mittel |
| `ui-egui/dialogs_dense.rs:2063-2069` | Feld | liest `-30 deg` | muss auch gelten: `−30°` | Schrittpfeile eines Winkelfelds mit Obergrenze | gering |
| `ui-egui/loft_handles.rs:570-574` | Feld | `-30 deg`, `-0 deg` möglich | `−30°` | Ausformung: Winkel am ersten oder letzten Profil | mittel |
| `ui-egui/loft_handles.rs:494` | Anzeige | `… between -85 and 85 …` | `… between −85° and 85° …` | Ausformung: Winkel 90 eingeben | gering |
| `ui-egui/loft_handles.rs:1102` | Anzeige | `-30°`, `-0°` möglich | `−30°` | Ausformung: Winkelgriff in der Ansicht ziehen | mittel |
| `ui-egui/dialogs_gear.rs:187,197,209` | Feld | `-0.5`, `-15°`, `-3 mm` | `−0.5`, `−15°`, `−3 mm` | Zahnrad: Profilverschiebung, Schrägungswinkel, Bohrungsversatz | mittel |
| `ui-egui/dialogs_rotate_member.rs:135,182,202` | Feld | `-90 deg` | `−90°` | Träger drehen: bearbeiten oder parallel ausrichten | mittel |
| `ui-egui/dialogs_frame_plate.rs:155-177` | Feld | `-20 mm`, `-15 deg` | `−20 mm`, `−15°` | Rahmenplatte bearbeiten: Versätze und Winkel | mittel |
| `ui-egui/dialogs_end_plate.rs:216-218,236` | Feld | `-93.3 mm` | `−93.3 mm` | Endplatte: linke und untere Seite (immer negativ) | hoch |
| `ui-egui/dialogs_shaft_spline.rs:1503-1516` | Anzeige | `-0.05 mm` | `−0.05 mm` | Keilwellenprofil: tatsächliche Spiele, wenn sich die Teile berühren würden (unsicher) | gering |
| `ui-egui/dialogs_sheet.rs:125,141` | Feld | `-0.8 mm` | `−0.8 mm` | Blechregel: von K-Faktor auf Biegeabzug umschalten (unsicher) | gering |
| `ui-egui/dialogs_surface.rs:1006` | Anzeige | `0, -1, 0`, `-0` möglich | `0, −1, 0` | Fläche teilen mit gespeicherter Richtung bearbeiten | gering |
| `ui-egui/forms_prototype/diagnostics.rs:373-375` | Anzeige | `1.234e-5` | `1.234e−5` oder `1.234 × 10⁻⁵` | Freiformen: Passungsdiagnose mit sehr kleiner Abweichung | gering |
| `ui-egui/forms_prototype/transform_feedback.rs:86-95` | Anzeige | `Move … X -5.00 mm`, `Rotate about Z -30.0°`, `-0.0°` möglich | `X −5.00 mm`, `−30.0°` | Freiformen: Auswahl verschieben oder drehen | hoch |
| `ui-egui/forms_prototype/controls.rs:376` | Anzeige | `X -5 mm` | `X −5 mm` | Freiformen, Fläche bearbeiten: als Ausdruck behaltene Wege | gering |
| `ui-egui/prefs/pen.rs:410-411` | Anzeige | `x -12°, y 30°`, `x -0°` möglich | `x −12°, y 30°` | Einstellungen, Stift: laufende Neigungsanzeige | gering |
| `ui-egui/place_gizmo/look.rs:373` | Anzeige | `-45°` | `−45°` | Drehring einer gesetzten Bohrung oder Prägung, Teil in der Baugruppe drehen | hoch |
| `ui-egui/place_gizmo/emboss.rs:348` | Feld | `-45 deg` | `−45°` | Prägung: Drehring ziehen | mittel |
| `ui-egui/place_gizmo/emboss.rs:379,381` | Feld | `-12.5 mm` | `−12.5 mm` | Prägung: Text oder Bild ziehen | hoch |
| `ui-egui/place_gizmo/frame_anchor.rs:346,705` | Feld | `-21.3 mm` | `−21.3 mm` | Rahmenträger: Versatzpfeil ziehen (Feld) | mittel |
| `ui-egui/place_gizmo/frame_anchor.rs:376` | Anzeige | `A -5.0 mm` | `A −5.0 mm` | Rahmenträger: Versatzpfeil ziehen (Beschriftung) | mittel |
| `ui-egui/place_gizmo/frame_anchor.rs:745` | Feld | `-22 deg` | `−22°` | Rahmenträger: Winkelbogen ziehen | mittel |
| `ui-egui/drag_extrude.rs:245,247` | Feld | `-12.5 mm` | `−12.5 mm` | Extrusion: Pfeil gegen die Skizzennormale ziehen | hoch |
| `ui-egui/primitive_placement.rs:122-127` | Feld | `-20 mm` | `−20 mm` | Quader, Zylinder, Kugel: Punkt wählen, Felder X, Y, Z | hoch |
| `ui-egui/primitive_placement.rs:195-197` | Feld | `-20 mm - (Width) / 2` | `−20 mm − (Width) / 2` | Quader mit Formel als Breite auf einen Punkt setzen | gering |
| `ui-egui/agent_chat/summary.rs:216,232` | Anzeige | `Extrude by -5 mm`; `(-45°)` | `Extrude by −5 mm`; `(−45°)` | Assistent: Schrittzeile eines abgeschlossenen Aufrufs | mittel |
| `ui-egui/panel_runtime/plugin.rs:560-562,565-567` | Anzeige | `-5.000 mm`; `-45°`; `-3` | `−5.000 mm`; `−45°`; `−3` | Plugin-Fenster mit Tabelle oder Wertzeile. Der Text wird auch als Zeilenkennung benutzt | gering |
| `ui-egui/material_card_review.rs:130,200,315` | Anzeige | `1.17e-5` | `1.17 × 10⁻⁵` | Materialkarte prüfen: Ausdehnungskoeffizient und andere kleine Werte | mittel |
| `ui-egui/agent_chat/hole_review.rs:47` | Feld | `-12.5` | `−12.5` | Assistent schlägt eine Bohrung vor: Prüfkarte, Position | mittel |
| `ui-egui/plugin_menu.rs:2168,2179` | Feld | `-5` | `−5` | Plugin-Feature mit gespeichertem Wert außerhalb des Bereichs bearbeiten | gering |
| `ui-kit/plugin_ui/mod.rs:395` | Anzeige | `-3` | `−3` | Plugin-Fenster, das eine Zahl als Text zeigt | gering |

### 2.8 Baugruppe, Gelenke, Bewegung (24 Zeilen)

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `ui-egui/dialogs_assembly.rs:785` | Feld | `-45 deg`, `-12 mm` | `−45°`, `−12 mm` | Gelenk bewegen, Gelenk bearbeiten, Gelenkgrenzen, Bewegungsschlüssel | hoch |
| `ui-egui/dialogs_assembly.rs:705,779` | Feld | `-45 deg` | `−45°` | Gelenk bewegen: Werte beim Öffnen | hoch |
| `ui-egui/dialogs_assembly.rs:549` | Feld | `-90 deg` | `−90°` | Gelenk: Grenzen eines Drehgelenks einschalten | hoch |
| `ui-egui/dialogs_assembly.rs:1187,1193-1197,1201` | Feld | `-45 deg`, `-12.5 mm`, `-90 deg` | `−45°`, `−12.5 mm`, `−90°` | Gelenk bearbeiten: Winkel, Versätze, Grenzen | hoch |
| `ui-egui/dialogs_assembly.rs:1250-1253` | Feld | `-30 deg`, Verhältnis `-2` | `−30°`, `−2` | Bewegungskopplung bearbeiten: Verhältnis, Versatz | mittel |
| `ui-egui/dialogs_assembly.rs:2056-2068` | Feld | `-(5 mm)`, `-(-5 mm)` | `−(5 mm)` | Gelenk mit gedrehtem zweitem Ursprung bearbeiten: Versatz mit umgekehrtem Vorzeichen | mittel |
| `ui-egui/dialogs_assembly.rs:2078-2083` | Feld | liest `-1 in` | muss auch gelten: `−1 in` | Gelenk bearbeiten: Versatz X und Y | gering |
| `ui-egui/dialogs_assembly.rs:2159,2165` | Feld | `-12.5 mm` | `−12.5 mm` | Gelenk mit gedrehtem zweitem Ursprung bearbeiten | mittel |
| `ui-egui/dialogs_assembly.rs:2465` | Feld | `-45.0 deg`, `-0.0 deg` möglich | `−45.0°` | Gelenk bewegen: Schieber unter dem Wert ziehen | hoch |
| `ui-egui/dialogs_assembly.rs:2468-2477` | Anzeige | `-180° … 180°  (no limits)`, `-100.00 mm … 100.00 mm  (no limits)` | `−180° … 180°` | Gelenk bewegen: Text unter dem Schieber | hoch |
| `ui-egui/dialogs_assembly.rs:2880-2900` | Feld | Feld `-35.2 deg`, Hinweis `Minimum … -35.2°` | `−35.2°` | Gelenk: Grenzen suchen | mittel |
| `ui-egui/dialogs_assembly.rs:4544` | Anzeige | `… stopped at -12.3 deg …` | `… stopped at −12.3° …` | Gelenk über eine geschlossene Kette oder einen Kontakt hinaus bewegen | mittel |
| `ui-egui/dialogs_assembly.rs:5615-5622` | Anzeige | `Lift -3…12 mm (Rise 15)`, `-10…20 deg` | `Lift −3…12 mm`, `−10…20°` | Browser: Zeiger auf eine Kurvenkopplung halten | gering |
| `ui-egui/dialogs_coupling.rs:197-199` | Anzeige | `-2 deg / deg`, `-0.1745 mm / deg` | `−2° / °` oder `−2`, `−0.1745 mm/°` | Zahnrad-, Zahnstangen- und Schraubgelenk: Verhältnis (Außenverzahnung ist immer negativ) | hoch |
| `ui-egui/dialogs_coupling.rs:219-223` | Anzeige | `-0.5` | `−0.5` | Gemeinsame Kürzung für Baugruppe, Kurve, Kopplung und Bedingungen | mittel |
| `ui-egui/dialogs_motion.rs:711-719` | Feld | `-45 deg`, `-12.5 mm` | `−45°`, `−12.5 mm` | Bewegungsstudie bearbeiten: Schlüsselwerte | hoch |
| `ui-egui/dialogs_constrain.rs:96,392` | Feld | `-5 mm` | `−5 mm` | Komponenten einschränken: Versatz | hoch |
| `ui-egui/dialogs_constrain.rs:424` | Feld | `-30 deg` | `−30°` | Winkelbedingung bearbeiten | mittel |
| `ui-egui/dialogs_capture.rs:106-116,156-159` | Feld | `-25 mm`, `-45 deg` | `−25 mm`, `−45°` | Erfasste Position bearbeiten: Wege und Gelenkwerte | hoch |
| `ui-egui/dialogs_capture.rs:185` | Anzeige | `0.0000, -1.0000, 0.0000`, `-0.0000` möglich | `0.0000, −1.0000, 0.0000` | Erfasste Position bearbeiten: Achse einer gedrehten Komponente | mittel |
| `ui-egui/dialogs_trace.rs:107-114` | Feld | `-45 deg`, `-12 mm` | `−45°`, `−12 mm` | Bahn eines Gelenks: Von und Bis | mittel |
| `ui-egui/tool_form/motion_controls.rs:7-16,55-58` | Anzeige | `-45.0 deg`, `-0.000 mm` möglich | `−45.0°`, `−0.123 mm` | Bewegungsstudie: Diagramm eines Gelenkwerts mit kleinstem, größtem und aktuellem Wert | hoch |
| `ui-egui/joint_handles.rs:916-918` | Anzeige | `-12.5°` | `−12.5°` | Teil mit Gelenk bewegen: Drehgriff rückwärts ziehen | hoch |
| `ui-egui/joint_handles.rs:930` | Anzeige | `-5.00 mm` | `−5.00 mm` | Teil auf einem Schiebegelenk rückwärts ziehen | hoch |

Toleranzstapel: `inspect.tolerance_stack` ist nur über API und MCP erreichbar, ein Fenster dafür habe ich nicht gefunden. Animation und Simulation zeigen ihre Werte in den Zeilen zur Bewegungsstudie.

### 2.9 Zeichnung im Fenster (6 Zeilen)

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `ui-egui/drawing_workspace/panels.rs:739-744` | Feld | `-0.1` | `−0.1` | Zeichnung, Maß bearbeiten: beide Abmaße auf einer Seite oder Grenzmaße | mittel |
| `ui-egui/drawing_workspace/panels.rs:868` | Feld | `-8 mm` | `−8 mm` | Zeichnung, Maß bearbeiten: Versatz, wenn die Maßlinie auf der anderen Seite liegt | hoch |
| `ui-egui/drawing_workspace/panels.rs:1022` | Anzeige | `-8 mm` | `−8 mm` | Zeichnung, Maß wählen: Zeile Versatz | mittel |
| `ui-egui/drawing_workspace/breaks.rs:223` | Feld | `-90°` | `−90°` | Zeichnung, Ansicht unterbrechen: Winkel. Vorgabe ist −90°, sofort sichtbar | hoch |
| `ui-egui/drawing_sheet_page/view_tools.rs:917` | Anzeige | `X +12.0 mm, Y -8.5 mm` | `X +12.0 mm, Y −8.5 mm` | Zeichnung: Ansicht nach unten oder links ziehen. Das `+` ist gesetzt, das Minus nicht | hoch |
| `ui-egui/drawing_workspace/detail.rs:235` | Feld | `-12.5` | `−12.5` | Zeichnung, Detailansicht bearbeiten: Mitte X und Y links oder unterhalb der Mitte | hoch |

### 2.10 Rendern (16 Zeilen)

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `ui-egui/render_ui/scene.rs:173` | Anzeige | `-45° · 1.00×` | `−45° · 1.00×` | Rendern: Szenenbaum, Zeile Umgebung | mittel |
| `ui-egui/render_workspace_environment.rs:212` | Anzeige | `-45°` | `−45°` | Rendern, Umgebung: Ring im Bild drehen | mittel |
| `ui-egui/render_workspace_environment.rs:232` | Feld | `-45°` | `−45°` | Rendern, Umgebung: Drehung | hoch |
| `ui-egui/render_workspace_light.rs:1019` | Feld | `-2.0 EV` | `−2.0 EV` | Rendern, Licht: Stärke | hoch |
| `ui-egui/render_workspace_light.rs:1057,1058` | Feld | `-30°` | `−30°` | Rendern, Licht: Winkel | mittel |
| `ui-egui/render_workspace_light.rs:1102,1154,1155` | Feld | `-120 mm` | `−120 mm` | Rendern, Licht: Zielpunkt und Kanten | mittel |
| `ui-egui/render_workspace_shot.rs:502` | Feld | `-1.5 EV` | `−1.5 EV` | Rendern, Aufnahme: Belichtung | hoch |
| `ui-egui/render_workspace_shot.rs:339,344` | Feld | `-12.5`; `-35°` | `−12.5`; `−35°` | Rendern, Aufnahme: Kamera | hoch |
| `ui-egui/render_workspace_cpu.rs:832` | Anzeige | `Rotation: -45.0°` | `Rotation: −45.0°` | Rendern: Angaben zur Umgebung eines fertigen Bilds | gering |
| `ui-egui/render_workspace_hdr.rs:226,227` | Anzeige | `CIE xy · B (0.000100, -0.077000)` | `(0.000100, −0.077000)` | Rendern: Angaben zu einer HDR-Quelle mit großem Farbraum | gering |
| `ui-egui/render_workspace_library.rs:980` | Feld | `-45°` | `−45°` | Rendern, Materialbibliothek: Winkel der Abbildung | mittel |
| `ui-egui/render_workspace_surface_import.rs:267` | Feld | `-45°` | `−45°` | Rendern: Oberflächentexturen einlesen, Winkel | gering |
| `ui-egui/render_workspace_library_review.rs:244` | Feld | `-12.5 mm` | `−12.5 mm` | Rendern, Materialbibliothek prüfen: Koordinaten | gering |
| `ui-egui/render_workspace_environment.rs:1061,1121` | Feld | `-100`; `-0.5` | `−100`; `−0.5` | Rendern, Umgebung: Nebelvolumen, Anisotropie | gering |
| `ui-egui/render_workspace_materials.rs:630,843` | Feld | `-0.5` | `−0.5` | Rendern, Materialien: Lage der Abbildung, Anisotropie | gering |
| `ui-egui/render_workspace_effects.rs:43` | Feld | `-0.10` | `−0.10` | Rendern, Objektiv: Verzeichnung | mittel |

### 2.11 Meldungen und Fehlertexte (83 Zeilen)

Diese Sätze entstehen in den tieferen Crates und stehen genauso in der JSON-Antwort. Umgesetzt werden sie erst auf dem Weg ins Fenster (Abschnitt 7.3), die Dateien hier bleiben unverändert.

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `engine/cmd/parameters.rs:1253,1255` | Anzeige | `w - 25 = -5.0000 mm` (immer 4 Stellen, auch `-0.0000 mm`) | `w - 25 = −5.0000 mm`, nie `-0.0000`. Links vom `=` steht Text des Nutzers, der bleibt | Parametername in ein Formelfeld tippen: Vorschlagsliste (geht nicht durch die Übersetzung) | mittel |
| `engine/cmd/limit_warnings.rs:25` | Meldung | „joint `Hinge`: the requested angle is -120 deg, below its min limit of -90 deg; the value is held at the limit“ | `−120°, below its min limit of −90°` | Gelenk oder Bewegungsschlüssel über eine Grenze hinaus | mittel |
| `engine/cmd/joints.rs:2743` | Meldung | `J1 angle starts at -90 deg, inside its limits [-90, 90], not at -120 deg: the part moved there as it was joined` | `−90°`, `[−90, 90]`, `−120°` | Gelenk mit Grenzen, in denen die jetzige Lage nicht liegt | mittel |
| `engine/cmd/joints.rs:454` | Meldung | „offset `…` gives -5“ | `gives −5` | Bewegungskopplung mit unbrauchbarem Versatz (unsicher) | gering |
| `engine/cmd/features.rs:3995,4067,4021,4130` | Meldung | `no edge at [-10, 0, 5]: the nearest edge is 1.250 mm away` | `[−10, 0, 5]` | Verrundung oder Fase auf eine Kante, die es nicht mehr gibt | mittel |
| `engine/cmd/features.rs:2063,2077` | Meldung | `a pick is not on an edge: [-10, 0, 5] is 0.4 mm from the edge it took` | `[−10, 0, 5]` | Verrundung oder Fase, Auswahl knapp neben der Kante | gering |
| `engine/cmd/features.rs:2593` | Meldung | `no profile of Sketch1 contains the point [-5, 2]` | `[−5, 2]` | Extrusion oder Rotation mit Profil über einen Punkt | gering |
| `engine/cmd/features.rs:8842` | Meldung | „`position` [-5, 0, 10] is not on a face of a body; pick a point on the face to drill“ | `[−5, 0, 10]` | Bohrung mit einer Position neben der Fläche | gering |
| `engine/cmd/features.rs:9185` | Meldung | `the drill tip angle must be more than 0° and at most 180°, not -5°` | `not −5°` | Bohrung: Spitzenwinkel −5 eingeben | gering |
| `engine/cmd/features.rs:8607` | Meldung | „`head_gap` must be 0 to 12 mm (the head's diameter), not -1“ | `not −1` | Bohrung für Schraube: negativer Kopfabstand | gering |
| `engine/cmd/features.rs:6924` | Meldung | Abstand in der Meldung: `-5 mm` | `−5 mm` | Rechteckmuster mit unbrauchbarem Abstand (unsicher) | gering |
| `engine/cmd/features_more.rs:191` | Meldung | „`revolutions` 5 times `pitch` -2 mm is -10 mm, not the `height` 10 mm“ | `−2 mm`, `−10 mm` | Schraubenfeder mit widersprüchlichen Angaben | gering |
| `engine/cmd/features_more.rs:546,840` | Meldung | „no face of `Body1` at [-10, 0, 5]“ | `[−10, 0, 5]` | Prägung, Fläche ersetzen: Fläche fehlt | gering |
| `engine/cmd/surface.rs:451,1393` | Meldung | „no face of `Body1` at [-10, 0, 5]“ | `[−10, 0, 5]` | Flächenwerkzeuge: Fläche fehlt | gering |
| `engine/cmd/surface.rs:1054` | Meldung | „`exclude`: no face of `Body1` at Vec3 { x: -10.0, y: 0.0, z: 5.0 }“ | `[−10, 0, 5]` | Mittelfläche mit ausgeschlossener Fläche, die fehlt. Nebenbefund: Debug-Text `Vec3 { x: … }` | gering |
| `engine/cmd/sketch_face.rs:119,352` | Meldung | Meldung mit `[-10, 0, 5]` | `[−10, 0, 5]` | Skizze auf einer Fläche, die es nicht mehr gibt | gering |
| `engine/cmd/sketch_project.rs:185` | Meldung | „[-10, 0, 5] lies on edges of 2 bodies, A and B: name the one to project with `body`“ | `[−10, 0, 5]` | Kante projizieren, die zwei Körper teilen | gering |
| `engine/frames.rs:2461` | Meldung | „[-10, 0, 5] lies on 2 bodies, …: name the one to chamfer with `body`“ | `[−10, 0, 5]` | Fase in einer Komponente, Kante gehört zwei Körpern | gering |
| `engine/cmd/face.rs:314,323` | Meldung | `the face at [-10, 0, 5] is on A and B at once and they hold a face of the same name there` | `[−10, 0, 5]` | Werkzeug auf einer Stelle, an der zwei Flächen zusammenfallen | gering |
| `engine/cmd/net_edits.rs:135` | Meldung | `no face of a shown body at [-10, 0, 5]` | `[−10, 0, 5]` | Fläche neu aufbauen: Fläche fehlt | gering |
| `engine/cmd/sheet.rs:1398` | Meldung | `the fixed point (-10.000, 0.000, 5.000) is not on the sheet: pick a point on the face of the side that stays` | `(−10, 0, 5)` | Blech falten: Festpunkt liegt nicht auf dem Blech | gering |
| `engine/cmd/clearance.rs:1369` | Meldung | `overlap at [-1.000, 0.000, 2.000] could not be intersected by the boolean kernel` | `[−1, 0, 2]` | Prüfen, Abstand | gering |
| `engine/cmd/joints.rs:1922,2296` | Meldung | `the point [-10, 0, 5] is on the border between faces: …` | `[−10, 0, 5]` | Gelenk mit Auswahl auf einer Flächengrenze | gering |
| `engine/cmd/board_import.rs:634` | Meldung | `the board outline is not closed: there is a gap of 0.2 mm between (-5, 3) and (-5, 3.2)` | `(−5, 3)` | Leiterplatte einfügen, Umriss nicht geschlossen | gering |
| `engine/cmd/open_saved_model.rs:371,664,839,893` | Meldung | `its centre of mass is at (-10.000, 0.000, 5.000) saved, (…) rebuilt` | `(−10, 0, 5)` | Design öffnen, dessen gespeicherte Form von der neu berechneten abweicht | gering |
| `engine/cmd/model_select.rs:503,509,532` | Meldung | `normal [0, 0, -1]`, `reach -5 (nearest -10)` | `[0, 0, −1]`, `−5` | Flächen oder Kanten suchen, mehrdeutig (meist API) | gering |
| `engine/cmd/sketch_inspect.rs:166,171` | Meldung | `Body1 (-5,0,10)` | `Body1 (−5, 0, 10)` | Krümmungskamm auf unpassender Auswahl | gering |
| `engine/cmd/mesh.rs:97,123` | Meldung | „`from` and `to` (-10 mm to 10 mm) lie outside the mesh body, which reaches from -5 mm to 5 mm along the plane's normal“ | `−10 mm to 10 mm`, `−5 mm` | Netz in Schnitte zerlegen | mittel |
| `engine/cmd/cell_grid.rs:80,325,348,375,171,313` | Meldung | „`margin` must be 0 or more, not -3 mm“ | `not −3 mm` | Zellgitter: negative Werte | gering |
| `engine/cmd/tab_slot.rs:199` | Meldung | „`tab_width` must be more than 0 and at most … mm, not -3 mm“ | `not −3 mm` | Zapfen und Schlitz: negative Länge | gering |
| `engine/cmd/living_hinge.rs:50` | Meldung | „`slot_width` must be a finite length of at most … mm, not -2000000 mm“ | `−2000000 mm` | Filmscharnier: große negative Länge | gering |
| `engine/cmd/surface_boundary.rs:294` | Meldung | `c1.strength must be from … to …, not -1` | `not −1` | Randfläche: Stärke der Tangente | gering |
| `engine/cmd/sheet.rs:1193,1207` | Meldung | „`length` must be more than 0 and at most … mm, not -5“ | `not −5` | Einpresselement im Blech: negative Länge | gering |
| `engine/cmd/edit.rs:1806` | Meldung | `… is -1e31, past what a design file holds` | `−1e31` | Feature mit riesigem Wert bearbeiten | gering |
| `engine/cmd/construct.rs:285` | Meldung | „`…` is -1e31, past what a design file holds“ | `−1e31` | Konstruktionselement mit riesiger Koordinate (meist API) | gering |
| `engine/cmd/forms_prototype/pull.rs:395` | Meldung | `no selected Form point can be placed -2 mm off the target` | `−2 mm` | Freiform auf Körper ziehen, mit Versatz | gering |
| `engine/schema/check.rs:474` | Meldung | `… (got -5)` | `(got −5)` | Beliebiger Befehl mit Wert außerhalb des Bereichs | gering |
| `engine/generator/code_template.rs:927,949` | Meldung | `-5 is outside 0..10` | `−5` | Generator: Wert außerhalb seines Bereichs | gering |
| `engine/cmd/gears.rs:129` | Meldung | „`helix_angle` must be from -45 to 45 degrees“ | `from −45 to 45 degrees` | Zahnrad: Schrägungswinkel über 45° | gering |
| `engine/cmd/sketch.rs:3451,3632` | Meldung | „`sweep` must be between -360 and 360 degrees (not 0)“; `must be a number between -1e9 and 1e9` | `−360`, `−1e9` | Bogen und andere Skizzenbefehle mit Wert außerhalb des Bereichs | gering |
| `engine/params.rs:166` | Meldung | `must be a number between -1e9 and 1e9` | `between −1e9 and 1e9` | Beliebiger Befehl mit riesiger Zahl | gering |
| `engine/cmd/surface.rs:319,355,732` | Meldung | „each `crown` entry must be between -0.9 (flattest) and 3 (fullest)“ | `−0.9` | Flächenübergang oder Ausformung mit Wölbung unter −0.9 | gering |
| `doc/eval.rs:1978-1994` | Meldung | `… touches no other curve, at (-12.5, 4) in the sketch` | `… at (−12.5, 4) in the sketch` | Offene Skizze links oder unterhalb des Ursprungs extrudieren | mittel |
| `doc/eval.rs:1573,1601` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Mehrere Kanten verrunden, eine läuft über oder ist schon glatt | gering |
| `doc/eval.rs:1869,15623,18628,19676,20247,20426,20514,27583,27670` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Verrundung, Fase, Schräge, Eckfase, gemusterte Verrundung oder Fläche versetzen an negativer Koordinate | gering |
| `doc/eval.rs:20265-20334` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Fehlgeschlagene Verrundung mehrerer Kanten (liest den Punkt aus der Kernmeldung zurück, beide Seiten zusammen ändern) | mittel |
| `doc/eval.rs:27684,27699` | Meldung | „the -2 mm round offset of `Body1` gives an invalid body“ | `the −2 mm …` | Fläche versetzen mit negativem Abstand, der scheitert | mittel |
| `doc/eval.rs:31042,31046,31071,36108,37092,37410,39108,44138` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Bohrung mit geänderter Fläche, bis zum Nächsten, geteilte Fläche | gering |
| `doc/eval.rs:36700`, `kernel-api/src/error.rs:117-123` | Meldung | `… reaches 5 mm past it, near (-5, 10)` | `… near (−5, 10)` | Profil kreuzt die Drehachse | mittel |
| `kernel-api/src/error.rs:137`, `kernel-api/src/modelling.rs:289-294`, `kernel-api/src/validation.rs:119` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Wandung oder Versatz zu dick, Gültigkeitsprüfung | gering |
| `doc/eval_more.rs:1494,2086,2418,2908,3102,4214` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Lasche oder Umschlag im Blech | gering |
| `doc/eval_surface.rs:2487,3476` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Hinweis zur Flächenfase oder Verlängerung | gering |
| `doc/appearance.rs:886,889`, `doc/dogbone.rs:257`, `doc/frame_corners.rs:432`, `doc/hole_reference.rs:194,285`, `doc/joints_face.rs:121`, `doc/parting_draft.rs:1193` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Fläche oder Kante fehlt, Eckfreistich, Rahmenecke | gering |
| `doc/midsurface.rs:1051,1173,1320,2581,2757,3131,3193` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Mittelfläche eines Körpers links vom Ursprung | gering |
| `doc/sheet_hardware.rs:33-57,206` | Meldung | `The hole at (-12.5, -0) is …` | `The hole at (−12.5, 0) is …` | Einpresselement im ebenen Blech. Zeigt für ein Loch bei y = 0 heute `-0` | mittel |
| `doc/sheet_surface_convert.rs:202`, `doc/sheet_surface_features.rs:2745,2751,2796`, `doc/sheet_surface_profile.rs:169,303`, `doc/sheet_surface_cuts.rs:222` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | In Blech umwandeln, biegen, Lasche aus Profil | gering |
| `doc/tspline_surface.rs:1595,1613,2412` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | T-Spline-Fläche füllen oder bearbeiten | gering |
| `doc/sketch_equation.rs:169,175,257` | Meldung | `at t = -1.5: …` | `at t = −1.5: …` | Gleichungskurve, die an einer Stelle scheitert | mittel |
| `doc/eval_tab_slot.rs:290,337` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Zapfen und Schlitz auf einem Abschnitt ausgelassen (unsicher) | gering |
| `feature-fabrication/src/dogbone_body.rs:36`, `feature-mesh-fit/src/untessellator/brep.rs:260`, `feature-weld/src/weld_build.rs:688`, `feature-weld/src/weld_touch.rs:222` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Eckfreistich, Netzumwandlung, Schweißnaht stößt an | gering |
| `feature-cell-grid/src/lib.rs:317`, `feature-cell-grid/src/sketch.rs:394,400,408,610`, `feature-cell-grid/src/voronoi.rs:671,718,732` | Meldung | `cell (-3, 2) could not be trimmed`, `lattice offset (-1, 0)` | `cell (−3, 2) …` | Zellgitter um den Ursprung (unsicher) | gering |
| `io/src/kicad_in.rs:3142,4731`, `io/src/svg.rs:354`, `io/src/lib.rs:1509` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Leiterplatte oder SVG einlesen, offenes Netz schreiben | gering |
| `kernel-solidcore/src/blend.rs:1223,1250,2917`, `kernel-solidcore/src/blend_smlib.rs:289,731,844,944,952,963,971,980,985,989,1014,1022`, `smlib/src/lib.rs:260,265,268,289,309,314,325,335,342,362` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Verrundung, Fase oder Schräge scheitert im Kern | mittel |
| `kernel-solidcore/src/boundary_network.rs:177,278,805`, `kernel-solidcore/src/continuity.rs:161,247`, `kernel-solidcore/src/fill.rs:318`, `kernel-solidcore/src/offset_backend.rs:57,65`, `kernel-solidcore/src/smlib_boolean.rs:255`, `kernel-solidcore/src/smlib_sweeps.rs:1352`, `kernel-solidcore/src/surfaces.rs:1695,2158`, `kernel-solidcore/src/sweep_path.rs:343,345`, `kernel-solidcore/src/text.rs:9`, `kernel-solidcore/src/vertex_chamfer.rs:41,97`, `kernel-solidcore/src/iges_in.rs:1246` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Fläche, Sweep oder Boolesche Operation scheitert im Kern | gering |
| `kernel-solidcore/src/delete_face.rs:178-202` | Meldung | `the flat face facing -X at (-12.5, 0, 3)` | `the flat face facing −X at (−12.5, 0, 3)` | Fläche löschen, Rest ohne Kanten | gering |
| `sketch/src/freeform_offset/trim.rs:985,1788` | Meldung | Punkt in der Meldung: `(-12.5, 0, 3)` | `(−12.5, 0, 3)` | Spline zu weit versetzen | gering |
| `sketch/src/model.rs:1480,1943,3177` | Meldung | `(+-1000000000 mm)`, `dimension value -5` | `(±1000000000 mm)`, `dimension value −5` | DXF mit fast geradem Bogen einfügen, negatives Maß | gering |
| `doc/eval.rs:22626,22955,22996,23192` | Meldung | `the hole diameter must be more than 0.000002 mm, not -5 mm`; `… not -10°` | `… not −5 mm`; `… not −10°` | Bohrung: negativer Durchmesser, Tiefe oder Winkel | mittel |
| `doc/eval.rs:23606` | Meldung | `its end is -20000000 mm from the sketch plane` | `… −20000000 mm …` | Extrusion weiter als 10 km unter die Ebene | gering |
| `doc/eval_cell_grid.rs:97,131,143,216`, `doc/eval_net_edit.rs:75`, `doc/eval_surface.rs:1570`, `doc/eval_tab_slot.rs:75,77,87,109,119`, `doc/eval_more.rs:3033,4408`, `doc/frame.rs:646,656,662,675,848`, `doc/frame_corners.rs:145`, `doc/joints.rs:1538`, `doc/construct.rs:370`, `doc/sheet_surface_bead.rs:96,100`, `doc/expr.rs:1687` | Meldung | `must be positive (got -3)` | `… (got −3)` | Negativer Wert, wo nur positive gelten | gering |
| `doc/sheet.rs:649-655` | Meldung | `gives a K-factor of -0.1200` | `… −0.1200` | Biegeabzug, der nicht passt | gering |
| `doc/shaft_spline.rs:162,234,238,240,263,270,272,278,294,301`, `feature-shaft-spline/src/teeth_error.rs:345,804,808,810,842,853,854,863,879,886,932,947` | Meldung | `must be from -360 to 360 (degrees), not -400` | `… −360 to 360 (degrees), not −400` | Keilwellenprofil außerhalb des Bereichs | gering |
| `doc/document.rs:11292` | Meldung | `-1.000e8 deg` | `−1.000e8°` | Ebene im Winkel mit riesigem Winkel | gering |
| `doc/drawing_view.rs:76` | Meldung | „`direction[0]` is -1e40“ | `… −1e40` | Zeichnungsansicht mit eigener Richtung und riesiger Zahl (nur per Befehl) (unsicher) | gering |
| `feature-cam/src/lib.rs:104,107,122,139,149,159,165,175,183,194,210` | Meldung | `(got -3)`, `within +/-1000 mm`, `360 deg` | `(got −3)`, `within ±1000 mm`, `360°` | Kurvenscheibe mit ungültigen Werten | gering |
| `feature-cell-grid/src/lib.rs:110-143`, `feature-cell-grid/src/sketch.rs:90,96,99,440` | Meldung | `must be positive (got -3)` | `… (got −3)` | Zellgitter mit negativer Größe | gering |
| `kernel-solidcore/src/point_path.rs:201`, `kernel-solidcore/src/helix.rs:117` | Meldung | `t is -0.2: …` | `t is −0.2: …` | Punkt auf Pfad mit t = −0.2 | gering |
| `doc/expr.rs:1539,1605` | Meldung | `needs a number between -1 and 1` | `needs a number between −1 and 1` | Formel `asin(2)` (die Hilfe daneben schreibt schon `−1 < x < 1`) | mittel |
| `doc/eval_surface.rs:1407`, `kernel-solidcore/src/boundary.rs:61`, `kernel-solidcore/src/bridge.rs:840`, `kernel-solidcore/src/fill.rs:211,651,683`, `kernel-solidcore/src/surfaces.rs:3429` | Meldung | `between -0.9 and 3` | `between −0.9 and 3` | Wölbung außerhalb des Bereichs | gering |
| `kernel-solidcore/src/surface_extend.rs:205,2810` | Meldung | `between -90° and 90°` | `between −90° and 90°` | Fläche nach Gesetz verlängern | gering |
| `doc/physical_material.rs:400`, `doc/render_settings.rs:231`, `io/src/airfoil.rs:229` | Meldung | `-1 < nu < 0.5`, `-32 and 32 EV`, `-1..1` | `−1 < ν < 0.5`, `−32 and 32 EV`, `−1 to 1` | Querkontraktionszahl, Belichtung, Flügelprofildatei | gering |
| `doc/frame_cope.rs:228`, `doc/render_job.rs:425`, `doc/render_resources.rs:592` | Meldung | `within +/-1e6 rad` | `within ±1000000 rad` | Rohrschablone, Himmelsdrehung (`+/-`) | gering |
| `doc/parting_draft.rs:1165`, `kernel-api/src/sweep.rs:170`, `kernel-solidcore/src/sweep_path.rs:164`, `feature-mesh-fit/src/untessellator/validate.rs:97,110` | Meldung | `more than 0 deg and less than 45 deg` | `more than 0° and less than 45°` | Teilungsschräge, Netzumwandlung (` deg`) | gering |

Nur über API oder MCP erreichbar, bleiben unverändert (13 Zeilen):

| Datei und Zeile | Art | heute | soll | Auslöser | Schwere |
|---|---|---|---|---|---|
| `engine/cmd/joints.rs:3715` | Meldung | `angle is held to its limits, -90 to 90 deg` | `−90° to 90°` | API oder MCP | gering |
| `engine/cmd/motion_limits.rs:261,287` | Meldung | `… starts -95.000000 deg past its min limit of -90.000000 deg: the run starts on the limit` | `−95°`, `−90°`, ohne Nullen | API oder MCP | gering |
| `engine/cmd/motion_simulate_inputs.rs:327` | Meldung | „the drive on value 0 of joint `J` starts at -10.000000 deg but the joint is at 0.000000 deg“ | `−10°`, `0°` | API oder MCP | gering |
| `engine/cmd/sweep_clearance.rs:140,143` | Meldung | `the joint cannot be driven to -45: a closed loop stops it` | `−45` | API oder MCP | gering |
| `engine/cmd/features.rs:3571` | Meldung | „`corner` [-10, 0, 0] and `center` [0, 0, 0] mm place different boxes“ | `[−10, 0, 0]` | API oder MCP | gering |
| `engine/cmd/features.rs:10839` | Meldung | „`factor` 2 and `factors` [-1, 1, 1] both scale the bodies“ | `[−1, 1, 1]` | API oder MCP | gering |
| `engine/cmd/sketch.rs:3468,3478` | Meldung | „`sweep` -90 ends the arc at [0, -5], not at `end` [5, 0]“ | `−90`, `[0, −5]` | API oder MCP | gering |
| `engine/cmd/sketch.rs:7632,7637` | Meldung | „no sketch point within 0.01 mm of `near` [-5, 2]“ | `[−5, 2]` | API oder MCP | gering |
| `engine/cmd/sketch_create.rs:1314` | Meldung | „`knots` must not decrease, but -1 follows 0“ | `−1` | API oder MCP | gering |
| `engine/cmd/edit.rs:1580` | Meldung | „`position` -1 is negative: it counts the features to keep active“ | `−1` | API oder MCP | gering |
| `engine/cmd/component.rs:1975` | Meldung | `angle -1.57 was read as radians (-89.9544 deg): write `-1.57 deg` for degrees` | `−1.57`, `(−89.9544°)` | API oder MCP | gering |
| `engine/cmd/component_link.rs:5322` | Meldung | wie `component.rs:1975` | ebenso | API oder MCP | gering |
| `engine/cmd/tolerance_stack.rs:316` | Meldung | „`minus` (0.1) must be <= `plus` (-0.2)“ | `≤`, `(−0.2)` | API oder MCP | gering |

### 2.12 Kataloge

37 Texte enthalten ein ASCII-Minus vor einer Zahl. Im Englischen sind es drei Schlüssel, alle in `assets/locales/pending/`: `forms.bridge.twist_range` („from -256 to 256“), `forms.pull.invalid_offset` („from -1000 to 1000 mm“) und `ui.extend_type_tip`. Der Rest sind ihre Übersetzungen. Sechs englische Texte schreiben schon `−`, zum Beispiel `render.cpu_exposure_help` und `ui.view_angles_convention`.

## 3. Eingabe

### 3.1 Stellen, die `−` ablehnen oder falsch lesen

Alle nehmen `-` an.

| Datei und Zeile | Feld oder Eingabe | was bei `−5` passiert | Schwere |
|---|---|---|---|
| `doc/expr.rs:568 (auch 724, 967)` | Exponent in jeder Formel, `1e−3 mm` | unbekannter Parameter `e`. Gibt es einen Parameter `e`, wird still `1·e − 3` gerechnet | mittel |
| `ui-egui/drawing_workspace/placement.rs:50 parse_angle_deg` | Zeichnung, Ansicht: Winkel | Feld ungültig, Anwenden und OK gesperrt | mittel |
| `ui-egui/drawing_workspace/panels.rs:835 offset_mm` | Zeichnung, Maß bearbeiten: Versatz | Anwenden und OK gesperrt, ohne Grund | mittel |
| `ui-egui/drawing_workspace/detail.rs:242 RegionRows::boundary` | Zeichnung, Detailansicht: Mitte X, Y | Karte ungültig, Änderung geht verloren | mittel |
| `ui-egui/plugin_menu.rs:879` | Plugin-Formular, ganze Zahl | „… is outside the values it allows.“, Start gesperrt | mittel |
| `doc/weld_import.rs:195` | Schweißpunkte aus CSV | Zeile abgelehnt: „`−5` is not a number“ | mittel |
| `ui-egui/plugin_menu.rs:748` | Plugin-Formular, abhängige Felder | gilt still als leer | gering |
| `ui-egui/params_named.rs:1310` | schmales Parameterfenster | Schieber fehlt | gering |
| `ui-egui/configurations_ui.rs:488` | Tabelle der Konfigurationen | Einheit fehlt in der Zelle, Wert stimmt | gering |
| `ui-egui/dialogs_assembly.rs:4214` | Gelenk: Kraft, Geschwindigkeit, Dämpfung, Reibung | „Not a number“ | gering |
| `doc/config_rules.rs:436` | Regelwert einer Konfiguration | Einheit wird nicht festgeschrieben: wechselt der Nutzer die Einheit des Designs, ändert sich der Wert | mittel |
| `doc/document.rs:6491, doc/hole_reference.rs:245, doc/assembly.rs:948,973, doc/project.rs:1353, doc/project3d.rs:551` | gespeicherte Koordinaten und Richtungen | gilt nicht als Zahl: 0 (unsicher bei hole_reference), längere Formel oder Fehlermeldung | gering |
| `doc/params.rs:1175` | Parameter aus CSV, Spalte Wert | kein Wert, die Spalte Ausdruck zählt | gering |
| `io/src/point_cloud.rs:149` | Punktwolke aus Text | Zeile ausgelassen, Warnung mit Anzahl | gering |
| `io/src/airfoil.rs:240` | Flügelprofil aus Text | „line N: not a number“ | gering |
| `engine/generator/csv_table.rs:86` | Tabelle eines Generators | wird still Text | gering |
| `script/src/maths.rs:153` | Skript: `parse_int`, `parse_float` | Fehler | gering |
| `solidcraft-cli preview.rs:122, render.rs:99, lib.rs:2167` | `--section`, `--exposure`, `export-snapshot --param` | Fehler, bei `--param` fehlt die Einheit (unsicher) | gering |

Richtig nehmen `−` heute an: der Formelleser (`doc/expr.rs:638`) und damit alle Formel-, Längen- und Winkelfelder, `parse_number` im UI-Kit (`ui-kit/fields.rs:186`) mit allen Zahlenfeldern, die Schieberfelder, das Parameterfenster samt eingefügtem Block, die Wertfelder in der Ansicht, das Schweißfenster, die Toleranzfelder der Zeichnung (`panels.rs:760`) und der Materialeditor. Weitere 22 Stellen lesen Anzahlen und Größen, die nie negativ sein dürfen, dort ist die Ablehnung richtig.

### 3.2 Bedienhilfen, die den Feldtext selbst zerlegen

| Datei und Zeile | Bedienung | was bei `−5 mm` im Feld passiert | Schwere |
|---|---|---|---|
| `ui-kit/fields.rs:435 literal` | Beschriftung eines Feldes seitlich ziehen | reagiert nicht | mittel |
| `ui-egui/value_step.rs:302 plain, 344 rewritten` | Pfeiltasten, Mausrad, Schrittpfeile | reagieren nicht, Pfeile verschwinden | mittel |
| `ui-egui/dim_view.rs:3021 is_plain_value` | anderes Maß anklicken, während ein Wert im Feld steht | Name wird in den Text eingefügt: `−5 mmd10` | mittel |
| `ui-kit/fields.rs:395,404 step_count` | Pfeile eines Zählfelds | aus `−5` wird `−5 + 1` | gering |
| `ui-egui/length_input.rs:224 scaled` | Radius/Durchmesser umschalten | aus `−5 mm` wird `2 * (−5 mm)` | gering |
| `ui-egui/dialogs_assembly.rs:2056 signed_text, 2080 plain_number` | Gelenkversatz am gedrehten Teil | wird als Formel statt als Zahl gespeichert | gering |
| `ui-egui/dialogs_dense.rs:2065 degrees` | Winkel schrittweise bis zum Höchstwert | Höchstwert wird nicht geprüft | gering |

### 3.3 Felder, die ihren eigenen Text wieder lesen

Gefährlich sind zwei Muster:

- **Vergleich alter Text gegen neuer Text.** Steht im Feld `−5` und im Speicher `-5`, gilt das als Änderung. Folge: ein überflüssiger Rückgängig-Schritt, oder der genaue Wert wird durch den gerundeten ersetzt. Betroffen: `ui-kit/value_focus.rs:62`, `ui-kit/fields.rs:2742`, `ui-egui/hole_refs.rs:88,97`, `sketch_text.rs:798`, `feature_dims.rs:746`, `configurations_ui.rs:1066`, `params_dialog.rs:1098`, `dim_view.rs:1711`, `ui-kit/grid.rs:1220`, `doc/params.rs:831`.
- **Prüfung auf `"-0"`.** Rund ein Dutzend Stellen entfernen ein `-0` durch Textvergleich, etwa `canvas.rs:1247`, `length_input.rs:145,188,199`, `viewport_status.rs:79`, `dialogs_coupling.rs:222`, `drawing_workspace/panels.rs:743`. Wer davor `−` schreibt, zeigt `−0`.

Zwei Stellen lesen sogar die eigene Anzeige mit einfachem `parse` zurück: `params_dialog.rs:349` und `dialogs_motion.rs:716`.

Beides verschwindet, wenn der Puffer immer `-` enthält und nur die gemalten Zeichen `−` sind. egui bietet dafür `TextEdit::layouter`. Ich habe das außerhalb des Repos mit der im Projekt liegenden egui-Fassung ausprobiert, ein Zeichen gegen ein Zeichen:

- Fokus, Ende, Tippen, Pfeiltaste, Auswahl mit Umschalt, Kopieren, Ersetzen, Löschen, Rückgängig, Einfügen: Puffer, Cursor, Auswahl und Änderungsmeldung in jedem Schritt gleich wie beim Feld ohne Umwandlung.
- Zusätzlich getipptes oder eingefügtes `−` im Puffer sofort zu `-` gemacht: Text und Cursor wieder gleich. Einziger Unterschied: Wer ein `-` durch ein `−` ersetzt, bekommt dafür keinen eigenen Rückgängig-Schritt. Das ist richtig so, denn geändert hat sich nichts.

### 3.4 Halbgeviertstrich und andere Striche

`–` (U+2013) wird heute überall abgelehnt, `－` (U+FF0D) nur in Formeln angenommen, `﹣` (U+FE63) nirgends. Die Autokorrektur von Textprogrammen ersetzt einen Bindestrich beim Tippen oft durch `–`, deshalb kommt das Zeichen beim Einfügen vor.

Vorgeschlagene Regel:

| Zeichen | als Vorzeichen (am Anfang, nach Rechenzeichen, Klammer oder Komma) | zwischen zwei Werten |
|---|---|---|
| `-` `−` `﹣` `－` | Minus | Minus |
| `–` `‐` `‑` | Minus | ablehnen, mit klarer Meldung |

Begründung: `10–20` ist ein Bereich. Als `−10` gelesen, ergäbe das still ein falsches Maß. Vor einer Zahl ist `–` dagegen nie mehrdeutig. CLDR nennt für Deutsch, Englisch und Schwedisch eine Liste von Strichen, die ein nachsichtiger Leser als Minus nehmen soll. `–` steht für Englisch und Schwedisch darin, für Deutsch nicht. Die Regel ist also großzügiger als CLDR für Deutsch, aber nur an der Stelle ohne Zweifel. Gedankenstrich `—` bleibt abgelehnt.

Text in Anführungszeichen und Namen werden nie umgewandelt.

## 4. Wo `-` bleiben muss

### 4.1 Liste

| Was | Stellen | Grund |
|---|---|---|
| Gespeicherte Ausdrücke und Zahlen | `doc/params.rs:717-742`, `doc/document.rs:6475-6491,6551-6560`, `doc/assembly.rs:726-775`, `doc/config_rules.rs:406`, `engine/cmd/parameters.rs:506`, `engine/cmd/joints.rs:4851`, `engine/cmd/features.rs:4370,5073`, `engine/cmd/sketch_modify.rs:4995,5933,7257`, `engine/frames.rs:533,955`, `io/src/native_cad/design.rs:91,95` | Die Ausdrücke stehen in der Datei. Ausgabe 0.11.1 liest `−` in Formeln bereits (Test im Lexer), an den Stellen oben mit einfachem `parse::<f64>` aber nicht einmal der heutige Stand |
| Benannte Flächen und Kanten | `doc/persistent_name/write.rs:25`, `doc/persistent_name/parser.rs:95`, Schlüssel wie `edge@-5,0,10` in `engine/cmd/sketch_inspect.rs:239,613,621` | Kennungen, `box/-x` |
| Text, der Geometrie wird | `doc/text_params.rs:319-356`, `engine/cmd/sketch_create.rs:456` | siehe 3.3 |
| Teilenummern und daraus Stückliste, Schriftfeld, STEP-Kennung | `doc/metadata.rs:481,510-520` | würde Teilenummern alter Designs still umbenennen |
| Namen, die der Befehl vergibt | `engine/cmd/mesh.rs:304` („Section 1 of 3 (-5 mm)“) | gespeicherter Name |
| JSON von CLI, MCP, Steuerkanal | `mcp/src/tools.rs:1936,1993,1999`, `engine/selection_context.rs:658-669`, alle Antworten der Befehle | wird von Programmen gelesen. `mcp/src/mesh_warnings.rs:58-60` liest sogar Zahlen aus Warnsätzen |
| Fehlertexte in der JSON-Antwort | Tabelle 2.5 | gleiche Sätze wie im Fenster. Umgesetzt wird erst im Fenster |
| CSV | `engine/cmd/parameters.rs:1020`, `doc/params.rs:1111`, `engine/cmd/motion.rs:2122`, `motion_load_case_export.rs:30`, `sheet.rs:3037` | Tabellenkalkulationen lesen `−5` nicht als Zahl |
| STEP, IGES, STL, OBJ, URDF, DXF-Gruppencodes, SVG-Pfade, PDF-Operatoren, G-Code | `kernel-solidcore/src/step_out/pmi.rs:511`, `iges_out.rs:33`, `io/src/lib.rs:1723`, `obj.rs:437`, `urdf.rs:2676`, `svg_out.rs:130`, `dxf_out.rs:609`, `paper/pdf/text.rs:264` | Formate verlangen ASCII |
| Zwischenablage für Tensoren und Matrizen | `ui-egui/design_properties.rs:538,903` | wird in andere Programme eingefügt |
| Normteile, Gewinde, Rohre | `M8x1`, `1/4-20 UNC`, `RSC 203x89` | Bezeichnungen, mit denen gesucht und verglichen wird |
| Schnittbezeichnung `B-B`, Schweißangabe `50-100` (Länge-Teilung) | `doc/drawing/view.rs:787`, `feature-weld/src/symbol_drawing.rs:724` | Bindestrich, kein Minus |
| Zählwort `4X` bei ASME | `ui-egui/dim_view.rs:2560`, `Repeat::X` in `doc/drafting_profile.rs:144` | Schreibweise der Norm, hängt schon am Zeichnungsprofil |

Ältere Versionen: 0.11.1 (`b01b9689c8`) liest `−`, `×`, `÷`, `°` in Formeln, ein Test dort deckt es ab. Seit wann genau, ließ sich in diesem Klon nicht feststellen. Heute wird ein getipptes `−5 in` auch so gespeichert (`doc/params.rs:679`). Mit dem Vorschlag aus 3.3 landet immer `-` in der Datei.

### 4.2 DXF, PDF, SVG

- **DXF eines Blatts:** Die Schrift steht als Kurven darin, nicht als Text (geprüft: kein `TEXT`, kein `MTEXT` in der Ausgabe). Das Minus kann dort nicht verloren gehen, ein Suchen nach Text gibt es nicht. Wo der Schreiber echten Text ausgibt, schreibt er `−` als `\U+2212` (`io/src/dxf_out/text_encode.rs`), und die eigene Einlesefunktion versteht es wieder.
- **PDF:** Zeichen und Rückübersetzung (`ToUnicode`) stimmen. Aus der erzeugten Datei gelesen: `−0.05` mit U+2212 und daneben `-80.00` mit ASCII-Zeichen.
- **Schrift:** Alle mitgelieferten Textschriften enthalten U+2212, außer der reinen Symbolschrift `SolidCraftDrawingSymbols` und Noto Sans Arabic. Für diese springt die Ersatzschrift ein. Auf Papier wird ein Zeichen, das keine Schrift hat, mit Namen abgelehnt und nie als Kästchen gedruckt (`sketch/src/paper_text.rs`).
- **SVG eines Blatts:** Schrift als Umrisse (geprüft: kein `<text>`). Pfaddaten bleiben ASCII.

Ergebnis: Auf Zeichnungen steht einem echten Minus technisch nichts im Weg. Die Abmaße gehen diesen Weg heute schon.

### 4.3 3D-Text und Teilenummern aus Parametern

`doc/text_params.rs:319 show_number` macht aus `'STRIP' + k` mit k = −5 mm den Text `STRIP-5 mm`. Dieser Text wird bei jeder Berechnung neu gebildet und wird zu Skizzenkurven, also zu Geometrie. In der mitgelieferten Schrift ist `-` 0,333 em breit, `−` 0,584 em. Eine Umstellung würde bestehende Teile beim Öffnen verändern und Teilenummern umbenennen (`doc/metadata.rs:481`), bis in Stückliste, Schriftfeld und STEP.

Empfehlung: so lassen. Wer es trotzdem will, braucht einen Altwert im Dateiformat (`crates/doc/src/format/pending/`), die Zeile `Changes a default: yes` und eine Entscheidung der Maintainer. In einer Teilenummer ist der Bindestrich ohnehin das übliche Zeichen.

### 4.4 Zwischenablage

Empfehlung: **Kopiert wird `-`, auch wenn `−` zu sehen ist.** Eine Tabellenkalkulation liest `−5` als Text, damit wäre der häufigste Zweck des Kopierens kaputt. In SolidCraft selbst ist es gleich, beide Zeichen gelten.

Was dafür nötig ist:

- Eingabefelder kopieren aus dem Puffer, dort steht weiter `-`. Nichts zu tun.
- Messwerte haben schon einen eigenen Kopiertext (`copy_text`, `ui-egui/dialogs_dense.rs:3104`).
- Zwei Stellen kopieren den angezeigten Text und brauchen die Rückwandlung: `ui-egui/quick_measure.rs:414` und `ui-kit/layout.rs:1282 copy_cell`.
- Fehlertexte (`dialogs.rs:7360`) und das Nachrichtenprotokoll sind Prosa. Dort ist beides vertretbar, der Einfachheit halber wie angezeigt.

## 5. Weitere Zeichen

### 5.1 Gradzeichen statt `deg`

Zahlenfelder im UI-Kit zeigen `45°`, Formelfelder in den Dialogen `45 deg`, der Schrägengriff schreibt `5°` (`canvas.rs:4435`). Nebeneinander sichtbar sind also beide Schreibweisen.

| Datei und Zeile | heute | soll | Art |
|---|---|---|---|
| `ui-egui/params_dialog.rs:505` | `-45.0000 deg` | `−45.0000°` | Anzeige |
| `ui-egui/timeline_2d/assembly.rs:86` | `[-90.0 deg, 90.0 deg]` | `[−90.0°, 90.0°]` | Anzeige |
| `ui-egui/dialogs_coupling.rs:197-199` | `-2 deg / deg`, `-0.1745 mm / deg` | `−2`, `−0.1745 mm/°` | Anzeige |
| `ui-egui/tool_form/motion_controls.rs:7-16` | `-45.0 deg` | `−45.0°` | Anzeige |
| `ui-egui/dialogs_assembly.rs:4544, 5615` | `stopped at -12.3 deg` | `stopped at −12.3°` | Anzeige |
| `ui-egui/loft_handles.rs:494` | `between -85 and 85` | `between −85° and 85°` | Meldung |
| `ui-egui/sketch_dims.rs:637`, `dialogs.rs:10442`, `dialogs_move.rs:1479`, `dialogs_assembly.rs:549, 785, 2465`, `canvas.rs:1196, 5096`, `sketch_transform_ui.rs:25`, `sketch_modify_ui.rs:609`, `dialogs_helix.rs:245`, `dialogs_constrain.rs:424`, `dialogs_thread.rs`, `dialogs_shaft_spline.rs`, `loft_handles.rs:570`, `place_gizmo/emboss.rs:348`, `place_gizmo/frame_anchor.rs:745` | `45 deg` im Feld | `45°` | Feld, wird gespeichert |
| `ui-egui/sketch_move_ui.rs:483` | `-30.000000000000 deg` | `−30°` | Feld, 12 Stellen sind ein eigener Fehler |
| `ui-kit/number_pad.rs:34` | Taste `deg` | Taste `°` | Bedienung |
| `doc/document.rs:11292, 11296`, `doc/parting_draft.rs:1165`, `kernel-api/src/sweep.rs:170`, `feature-cam/src/lib.rs:159, 183, 194, 210`, `feature-mesh-fit/src/untessellator/validate.rs:97, 110`, `engine/cmd/limit_warnings.rs:25`, `engine/cmd/joints.rs:2743, 3715` | `more than 0 deg` | `more than 0°` | Meldung |

Bei Feldern ist das mehr als Malen: `deg` und `°` sind verschieden lang, der Trick mit dem Layouter geht nicht. Der Feldtext wird gespeichert. Ältere Versionen lesen `°`, das wäre also verträglich, aber viele Tests erwarten `deg`. Deshalb ein eigenes Paket nach einer Entscheidung.

### 5.2 Malzeichen

| Datei und Zeile | heute | soll |
|---|---|---|
| `ui-egui/dialogs_sheet.rs:1822` | `90.0° … 20.0 mm x 40.0 mm` | `20.0 mm × 40.0 mm` |
| `ui-egui/home.rs:305` | `640 x 480 pixels` | `640 × 480` |
| `ui-egui/agent_cursor.rs:116` | `1.50x` | `1.50×` |
| `geom/src/drawing_sheet.rs:416` | `210 x 297 mm` (Blattgröße) | `210 × 297 mm` |
| `engine/cmd/drawing_note.rs:362`, `engine/cmd/canvas_sketch.rs:64`, `engine/cmd/compare_picture.rs:170, 242, 320`, `doc/eval_edit_face.rs:76`, `gpu/src/path/mod.rs:1308`, `window-gpu/src/painter.rs:520`, `craft-plugin/src/screen.rs:146` | `x` in Meldungen | `×` |
| `doc/drawing/hole_callout.rs:2207`, `doc/drawing/hardware_callout.rs:109` | `⌀6.6 THRU (x2)` | `(×2)`. Nur in der Antwort von `drawing.hole_callout` mit `count: after`, nicht auf dem Blatt. Ein Test pinnt die Schreibweise |
| `assets/locales/es.json`: `render.output_size_profile`, `render.output_size_method_profile` | `{width}x{height}` | `×` |

Bleiben: Gewinde `M5x0.5`, Rohrnamen, Teilenamen (`engine/cmd/parts.rs:1152`). ISO schreibt Gewinde mit `×`, die Namen dienen hier aber zum Suchen und Vergleichen, und das Gewindefeld liest `x`.

### 5.3 Plusminus

`doc/frame_cope.rs:228`, `doc/render_job.rs:425`, `doc/render_resources.rs:592`, `engine-cam/src/lib.rs:165`, `feature-cam/src/lib.rs:139`, `engine/cmd/render/environment.rs:24`, `engine/cmd/render.rs:84` (Beschreibung, kann bleiben), `render/src/lighting/environment.rs:151`, `render/src/job/cpu_sky.rs:26`, `volume.rs:36`, `aging.rs:187`, `render/src/mapping.rs:28, 31` mit `+/-`. `sketch/src/model.rs:1480, 3177` mit `+-1000000000 mm`: erscheint zum Beispiel beim Einfügen einer DXF mit einem fast geraden Bogen (Skript `04-meldung-plusminus.json`). Kataloge: zwei Texte in `vi.json` (`Signed axes`, `ui.navigator.cube_removed`).

### 5.4 Auslassungspunkte

6797 Katalogtexte nutzen `…`, 373 noch `...`. Im Englischen sind es 14: `Export design library...`, `Open library...`, `cmd.ui.appBarCustomize`, `file_load.plugin_importing`, `file_load.plugin_preparing`, `file_load.preparing_thumbnail`, `file_load.preparing_view`, `file_load.reading`, `file_load.reading_percent`, `file_load.stopping`, `prefs.general.import`, `prefs.shortcuts_press`, `prefs.value_boxes_in_view_tip`, `ui.trace_region_item`. Schlüssel bleiben, nur der Text ändert sich, wie in PR 36516.

Im Code: `ui-egui/browser.rs:5101`, `dialogs_library.rs:179, 235`, `dialogs_weld.rs:896`, `render_ui/appearance.rs:295`, `engine/cmd/edit.rs:46`, `engine/title_block_text.rs:286` (steht gedruckt im Schriftfeld), `engine/plugin.rs:654`, `engine/plugin/package.rs:112`, `engine/cmd/contact_sweep.rs:178`, `doc/config_styles.rs:146`, `io/src/excellon.rs:1041`, `io/src/gerber.rs:1170`, `io/src/gerber_set.rs:143`.

### 5.5 Einheiten, Hochzahlen, Vergleichszeichen

| Datei und Zeile | heute | soll |
|---|---|---|
| `ui-egui/dialogs_assembly.rs:2357` | `N m`, `N m s/rad`, `N s/m` | `N·m`, `N·m·s/rad`, `N·s/m`, wie `engine/cmd/motion_simulate_inputs.rs:472` |
| `feature-cell-grid/src/sketch.rs:440, 451` | `mm2` | `mm²` |
| `io/src/catalog/entry.rs:120` | `g/cm3` | `g/cm³` |
| `engine/cmd/generator.rs:397` | `mm3` | `mm³` |
| `zh-TW.json`: `material.editor.density_range` | `g/cm3` | `g/cm³` |
| `doc/expr.rs:211, 213` | Hilfe `1 when a <= b` | `a ≤ b`. Der Leser kennt `<=` ohnehin nicht, `le(a, b)` ist die Schreibweise |
| `engine/cmd/tolerance_stack.rs:305, 316`, `doc/eval_more.rs:3033`, `feature-weld/src/weld.rs:1102`, `feature-cam/src/lib.rs:149, 175` | `<=`, `>=`, `!=` | `≤`, `≥`, `≠` |
| `ui-egui/material_card_review.rs:130`, `brush_3d.rs:153`, `surface_types_view.rs:245`, `forms_prototype/diagnostics.rs:373` | `1.17e-5` | `1.17 × 10⁻⁵`. Mindestens `1.17e−5` |
| `doc/physical_material.rs:400` | `-1 < nu < 0.5` | `−1 < ν < 0.5` |

### 5.6 `-0` statt `0`

Sicher sichtbar: `doc/sheet_hardware.rs:33 mm()` hat keinen Schutz und bekommt an der Aufrufstelle `-center.y`. Ein Loch auf y = 0 steht in der Meldung als `(-12.5, -0)`.

Möglich, wenn ein Wert knapp unter null liegt: `prefs.rs:3040, 3084`, `length_input.rs:169`, `snap_wake.rs:470`, `dialogs.rs:6177`, `dialogs_dense.rs:2637`, `dialogs_assembly.rs:2465`, `dialogs_capture.rs:185`, `design_properties.rs:730`, `quick_measure.rs:280`, `loft_handles.rs:570, 1102`, `sketch_dims.rs:635`, `sketch_move_ui.rs:483`, `sketch_cursor_readout.rs:32`, `joint_handles.rs:916`, `drawing_sheet_page/view_tools.rs:917`, `browser/range_track.rs:495`, `tool_form/motion_controls.rs:7`, `forms_prototype/transform_feedback.rs:86`, `engine/cmd/parameters.rs:1253`, `engine/selection_context.rs:658` (JSON). Die Tests in `display-units/src/lib.rs` und `doc/display_units.rs` legen `-0.00` sogar fest, weil die Funktion auch Felder speist. Der neue Helfer für die Anzeige löst das mit.

### 5.7 Bereiche, Minuten, Zoll, Leerzeichen

- **Bereiche:** `0-255` und `0-1` in `color.gamma` und `color.linear`, dazu `0-100` in tschechischen Texten. Soll `0–255` mit Halbgeviertstrich. Normnamen wie `ISO 7380-1` behalten den Bindestrich.
- **Winkelminuten:** Die Zeichnung schreibt Minuten schon mit `′`. Kein Fund.
- **Zoll:** `ui.end_plate.snap_fine_in` und `snap_coarse_in` mit `0.1"`, `0.5"`. Soll `0.1 in` oder `0.1″`. Sonst schreibt das Programm `in`.
- **Leerraum zwischen Zahl und Einheit:** Kataloge sauber. Im Code nur Namen von Kunststoff- und Blechregeln (`ABS (1.5mm)`), die gespeichert sind und bleiben.

### 5.8 Geprüft, ohne Fund

`µ` und `μ` werden nicht gemischt, die Eingabe nimmt beide. `º` statt `°`: keiner. `√`, `π`, `Ω`, `Δ`, `≈`: kein falscher Ersatz gefunden. `∞`: `inf` erscheint nirgends als Text, es heißt „no limits“. `Ø` als Durchmesser ist seit PR 36516 weg.

## 6. Zeichen, die als leeres Kästchen erscheinen können

Schriftkette der Oberfläche: IBM Plex, Ubuntu, Noto Emoji, Symbolschrift von egui, eigene Zeichnungssymbole, Hack. Verglichen mit allen Zeichen in Code und Katalogen:

| Zeichen | Stelle | Befund |
|---|---|---|
| `ⓘ` U+24D8 | `ui-egui/drawing_workspace/panels.rs:365` und `:1036` | in keiner dieser Schriften. Nur die CJK-Schriften haben es, und die kommen vom System oder werden im Web erst bei chinesischem, japanischem oder koreanischem Text geladen. Im Web und auf Rechnern ohne CJK-Schrift ein leeres Kästchen. Auf dem Mac ist meist eine da, der Fehler zeigt sich dort also eher nicht |
| `⌥` U+2325 | Katalog `prefs.trackpad_zoom_modifier.alt` | in keiner mitgelieferten Schrift, Ersatz über das System möglich. Auf dem Mac unkritisch (unsicher für die anderen) |
| `⊿ ⊓` und andere Schweißzeichen | `ui-egui/model_weld_symbols.rs:255` | werden vorher geprüft (`has_glyphs`), sonst steht der Name. Kein Fund |
| `⊥` | `ui-egui/inference.rs:51` | wird als Bild gezeichnet, nicht als Text. Kein Fund |
| `−`, `×`, `±`, `≤`, `°`, `″`, `…`, `⁻⁵` | alle Vorschläge hier | in IBM Plex enthalten. Kein Risiko |
| vom Nutzer gewählte Schriften | Skizzentext, Zeichnung | können `−` nicht enthalten. Papier nimmt dann eine Ersatzschrift. Skizzentext bleibt ohnehin bei `-` (4.3) |

## 7. Vorschlag zur Umsetzung

### 7.1 Eine Stelle für Zeichen und Zahl

In `crates/display-units`, der Crate ohne Abhängigkeiten, die alle nutzen dürfen, kommen drei kleine Teile dazu:

- `Signed(f64)` mit `Display`: beachtet die Stellenzahl, schreibt `−`, und schreibt kein Vorzeichen, wenn die gerundete Zahl null ist. Aus `format!("{v:.2} mm")` wird `format!("{:.2} mm", Signed(v))`.
- `typed(text)`: macht aus den Strichen in 3.4 ein `-`. Für den Formelleser, `parse_number` und die Stellen in 3.1.
- `shown(text)`: macht in einem fertigen Satz aus `-` vor einer Ziffer ein `−`, wenn davor nichts, ein Leerzeichen, eine öffnende Klammer, ein Komma oder ein Rechenzeichen steht. Text in Backticks und Anführungszeichen, Namen, Gewinde und Bereiche bleiben. Für Felder (nur gemalt) und Meldungen.

`length_number` und `format_length` bleiben, wie sie sind, weil sie Felder und Dateien speisen.

### 7.2 Felder

Fünf Stellen im UI-Kit: `fields.rs:1504 editor_with` (nur Formelfelder), `fields.rs:2095 cell_editor_frame` (nur Zellen mit Werten, nicht mit Namen), `fields.rs:3293 canvas_value_field`, `fields.rs:3336 placement_field` und für Zahlenfelder `value_focus.rs:36, 86` mit `Style::number_formatter`. Dort wird gemalt (`shown`) und Getipptes gefaltet (`typed`). Die 102 Zeilen „Feld“ und die 7 Bedienhilfen aus 3.2 erledigen sich damit, ohne dass sie einzeln geändert werden. Ausnahme sind Stellen mit eigenem Formatierer: `drawing_workspace/breaks.rs:223`, `drawing_workspace/detail.rs:235`, `canvas.rs:4435`.

### 7.3 Meldungen

Umwandlung einmal am Ausgang: im Ergebnis von `Locale::diagnostic` (`ui-egui/i18n.rs:571`) und `friendly_error` (`ui-egui/lib.rs:7951`), nach dem Abgleich mit den Katalogen. JSON, CLI und MCP bekommen den alten Text. Daran vorbei gehen heute `expression_complete.rs:338`, `dialogs_generator.rs:204` und `dialogs_midsurface.rs:170`, die brauchen den Aufruf selbst.

### 7.4 Die Prüfung, die neue Stellen findet

Eine Suche im Quelltext taugt für Zahlen nicht: `{v:.2}` ist tausendfach richtig, weil der Wert nie negativ wird oder in eine Datei geht. Zuverlässig ist nur, was gemalt wird. Vorschlag aus zwei Teilen:

1. **Wächter im Testgerüst.** `Harness` (`ui-egui/scenario.rs`) zeichnet in den Oberflächentests echte Bilder. `any_painted_text` (`ui-kit/type_face.rs:199`) liefert jeden gemalten Text. Ein Prüfschritt nach jedem Bild schlägt fehl, wenn ein Text ein ASCII-Minus als Vorzeichen hat, also genau dort, wo `shown(text)` ihn ändern würde. Damit prüfen alle vorhandenen Dialogtests nebenbei mit, auch für künftige Dialoge. Von Tests selbst eingegebener freier Text und Codeblöcke im Hilfefenster brauchen eine kurze Ausnahmeliste, die nur kürzer werden darf.
2. **Katalogprüfung in `cargo xtask lists`.** Dort werden alle Kataloge schon gelesen. Neu: kein `-` vor einer Zahl, kein `...`, kein `+/-`, kein `mm2`.

Grenze: Der Wächter sieht nur, was ein Test malt und wo dabei ein negativer Wert vorkommt. Dafür gehört ein Test dazu, der ein Modell links unter dem Ursprung aufbaut und Messen, Eigenschaften, Parameter und jeden Dialog öffnet. Text auf dem Zeichnungsblatt wird als Umriss gezeichnet und läuft nicht durch diesen Weg, den decken die Tests von `reading_label` ab.

### 7.5 Was vorhandene Prüfungen dazu brauchen

- `cargo xtask lists`: prüft heute nur Sortierung und Doppelte. Geänderte Texte brauchen nichts weiter. Neue Texte kommen nach `assets/locales/pending/<name>.json`.
- `det`: betrifft die Bits der Rechenfunktionen in solidcore, keine Texte. Nicht betroffen.
- Goldens: `doc/feature_walk_tests/golden_*.txt`, die von solidcore und `kernel-cases` enthalten keine angezeigten Maße. Nicht betroffen.
- Tests mit festem `-`: `doc/drawing/dimension_tests.rs:869`, `doc/drawing/length_format.rs:132`, `engine/cmd/drawing_dimension_tests.rs:1100`, `drawing_dimension_paper_tests.rs:1590`, `sketch/src/tests.rs:6210`. Dazu die Tests im Fenster, die gemalten Text vergleichen: 879 Textmuster mit `-` und Ziffer in den Testdateien von `ui-egui` und `ui-kit`, die meisten davon Befehle und Feldtext, die gleich bleiben. Wie viele wirklich anzupassen sind, zeigt erst der erste Lauf.
- `cargo xtask shared`: baut `display-units` einzeln, bleibt ohne Abhängigkeit grün.

### 7.6 Ist das eine geänderte Voreinstellung?

Nach `.agents/skills/solidcraft-preferences/SKILL.md` ist ein richtigeres Ergebnis kein geänderter Standard, eine bewusst gewählte Schreibweise zu ändern schon.

| Teil | `Changes a default:` |
|---|---|
| Anzeige im Fenster, Eingabe, Meldungen, Kataloge, `ⓘ` | `no` |
| Minus auf der Zeichnung im Vorgabeprofil | **Vorher fragen.** Der Kommentar in `dimension.rs:139` sagt ausdrücklich, dass das `-` bleiben soll (#15539), Tests legen es fest. Alte Zeichnungen sehen danach anders aus, Geometrie und Datei bleiben gleich |
| `45°` statt `45 deg` in Formelfeldern | **Vorher fragen.** Der gespeicherte Text neuer Features ändert sich |
| 3D-Text und Teilenummern | wäre `yes` mit Altwert. Empfehlung: nicht machen |

## 8. Regeln und Quellen

| Aussage | Quelle |
|---|---|
| Für das Minus ist U+2212 dem Bindestrich U+002D vorzuziehen | Unicode Technical Report 25, <https://www.unicode.org/reports/tr25/> |
| Die SI-Broschüre setzt in ihren Beispielen ein echtes Minus (`−0.234`), verlangt eine Null vor dem Dezimalzeichen, einen Leerraum zwischen Zahl und Einheit außer bei `°`, `′`, `″`, das `×` für Produkte von Zahlen und Punkt oder Leerraum zwischen Einheiten | SI Brochure, 9. Auflage, 5.4.3, 5.4.4, 5.4.6, <https://www.bipm.org/en/publications/si-brochure> |
| Dieselben Regeln für Leerraum, Punkt und `×` im amerikanischen Leitfaden | NIST SP 811, Kapitel 7, <https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-7-rules-and-style-conventions-expressing-values> |
| Als Minuszeichen für Zahlen nennt CLDR 49.1 U+2212 für Baskisch, Finnisch, Kroatisch, Norwegisch (Bokmål) und Schwedisch, für alle anderen Sprachen von SolidCraft U+002D, bei Arabisch und Hebräisch mit Richtungszeichen | CLDR-Daten `minusSign`, beschrieben in <https://www.unicode.org/reports/tr35/tr35-numbers.html> |
| Ein nachsichtiger Leser soll verschiedene Striche als Minus nehmen | ebenda, „Lenient Parsing“ |
| U+2032 und U+2033 für Minuten und Sekunden, U+2300 für Durchmesser, `Ω` als griechischer Buchstabe statt U+2126 | Unicode-Zeichentabellen, <https://www.unicode.org/charts/> |

**Nicht belegbar:** Die Texte von ISO 80000-1, ISO 80000-2, ISO 129-1, ISO 14405-1 und ASME Y14.5 waren nicht zugänglich (Seiten der Herausgeber lehnen automatische Abrufe ab, die Normen kosten Geld). Ich behaupte deshalb nicht, was dort zum Minuszeichen steht. Auch `doc/drafting_profile.rs` sagt über die eigenen ASME-Regeln, sie seien Allgemeinwissen und nicht aus der Norm gelesen.

**Soll die Sprache etwas ändern?** Nein. CLDR nennt für die meisten Sprachen `-`, das ist auf Tastatur und Datenaustausch ausgelegt, nicht auf technischen Satz. Wer danach geht, hätte Deutsch mit `-` und Finnisch mit `−`, in einer Oberfläche mit überall gleichen Zahlen. SolidCraft übersetzt auch Dezimalzeichen im Fenster nicht. Ein Minus für alle Sprachen ist einfacher und typografisch richtig.

**Soll die Norm der Zeichnung etwas ändern?** Beim Minus nein, ich habe keinen Beleg für einen Unterschied. Beim Dezimalzeichen, bei nachlaufenden Nullen und bei der Anzahl (`4X` oder `4×`) ist das Profil schon zuständig, das bleibt so.

## 9. Nebenbefunde, nicht Teil dieser Issues

1. **Messen zeigt eine Richtung als Länge.** Wer eine benannte Ebene oder Achse wählt, bekommt „Normal 0.00 mm, 0.00 mm, -1.00 mm“, in einem Zoll-Design also `-0.039 in` statt `-1` (`quick_measure.rs:286, 292`). „Normal“ und „Direction“ sind nicht übersetzt.
2. **Zeilen immer in mm, auch im Zoll-Design:** `snap_wake.rs:469`, `dialogs.rs:6177`, `dialogs_dense.rs:2637`, `dialogs_weld.rs:1617`.
3. **Debug-Text in einer Meldung:** Mittelfläche, `Vec3 { x: -10.0, y: 0.0, z: 5.0 }` (`engine/cmd/surface.rs:1054`).
4. **12 Nachkommastellen im Winkelfeld** beim Verschieben in der 3D-Skizze (`sketch_move_ui.rs:483`).
5. **Das Parameterfenster zeigt immer vier Stellen**, gleich was in den Einstellungen steht (`params_dialog.rs:505`).
6. **STEP mit PMI:** Der Ablehnungstext kann `+-0.05` enthalten (`kernel-solidcore/src/step_out/pmi.rs:511`).
7. **`display_units` gibt es doppelt**, die Crate `display-units` nutzt niemand.

## 10. Offene Entscheidungen

1. Zeichnung im Vorgabeprofil: `−20.00` statt `-20.00`? Empfehlung ja, mit Maintainer klären (#15539).
2. `–` als Vorzeichen annehmen, zwischen zwei Werten ablehnen? Empfehlung ja.
3. Formelfelder mit `45°` statt `45 deg`? Empfehlung ja, als letztes Paket.
4. 3D-Text und Teilenummern bei `-` lassen? Empfehlung ja.
5. Zwischenablage mit `-`? Empfehlung ja.
6. Wächter im Testgerüst statt Quelltextsuche? Empfehlung ja.
