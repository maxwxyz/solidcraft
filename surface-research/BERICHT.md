# 3D-Skizze, Flächen, Forms und NURBS in SolidCraft: Bestand, Lücken, Reihenfolge

Stand: 2026-12-25, `tangency-labs/solidcraft` `main` bei `0b976da3b` (Version 0.72.0 in `Cargo.toml`).
Erste Fassung: Tabelle aus dem Code. Quellen der Vergleichsprogramme folgen.

Grundlage: Befehle und Parameter im Code gelesen, nicht ausgeführt. „vorhanden“ heißt: Befehl mit Vertrag im Code.
`docs/features.md` ist älter als der Code. Dort fehlen unter anderem `surface.tspline*`, `surface.edit_face`, `surface.rebuild`,
`surface.from_net`, `surface.inset`, `sketch.helix`, `sketch.blend_curve3d`, `inspect.thickness`, `inspect.control_net*`.

## Tabelle, Fassung 1

Pfade ohne Angabe liegen in `crates/engine/src/cmd/`.

| Aufgabe | SolidCraft auf `main` | Schon behandelt in | Was fehlt | Prio |
|---|---|---|---|---|
| 3D-Skizze ohne Ebene starten | `sketch.create3d` (`sketch_3d.rs:47`), kein Ribbonplatz | 17140, 19426, 29823 | Einstieg im Ribbon | hoch, läuft |
| Frei im Raum zeichnen | `line3d`, `arc3d`, `spline3d`, `spline3d.control_point`, `point3d` | 11935, 24500, 29823, 32687 (Kreis) | Dreibein beim Zeichnen, Kreis im Raum | hoch, läuft |
| Bedingungen im Raum | 20 Arten in `crates/sketch/src/wire_solve.rs:265` | 10608, 25977, 32686 bis 32690, 39709 | Symmetrie, konzentrisch, auf Fläche, Hilfsgeometrie | hoch, läuft |
| Maße im Raum | Abstand, Achsabstand, Winkel, Radius, neu auch Durchmesser und Bogenlänge | 10608, 25977, 32688 | Punkt zu Linie, Linie zu Linie, Bedienung im Fenster | hoch, läuft |
| Projektion auf Fläche | `sketch.project_to_surface` (`sketch_project.rs:59`), Richtung `sketch` oder `curve` | 34067, 36473 | freie Richtung, Flächennormale, 3D-Quellen, mehrere Flächen | hoch, läuft |
| Schnittkurve | `sketch.intersection_curve` (`sketch_project.rs:64`) | keins | siehe kombinierte Kurve | mittel |
| Kombinierte Kurve aus zwei Ansichten | geht je Einzelkurve über `intersection_curve` mit `{sketch, curve}` auf beiden Seiten | keins gefunden | Kurvenketten, Richtung, Auffindbarkeit | hoch, neu |
| Parallelkurve auf Fläche | `surface.offset_curve` | 34046, 34047, 35318, 37082 | über glatte Kanten | mittel, läuft |
| Parallelkurve im Raum | `sketch.offset` nur in der Skizzenebene | keins gefunden | ganz | mittel, neu |
| Schraubenlinie | `sketch.helix` nur auf Zylinder- oder Kegelfläche | 20690, 38223 | ohne Trägerfläche, veränderliche Steigung | mittel |
| Verbindungskurve | `sketch.blend_curve3d` G1 bis G4 | 7831 | Punkt auf Kurve statt Ende, Fülle | erledigt bis auf Details |
| Trimmen, Verlängern im Raum | Linien und Bögen, Splines abgelehnt (`wire_modify.rs:152`) | 25678 | Splines | hoch |
| Spiegeln, Muster im Raum | fehlt | 32686, PR 39555 | Muster ohne Issue | mittel |
| Kurven glätten, neu aufbauen | 2D-PR | 34065, 34996, 34997, PR 34994 | Kette zu einer Kurve | mittel, neu |
| Ziehen, Drehen, Sweep, Loft | vorhanden, G0 bis G3 an Loft-Enden | 757, 34436, 36096, 37110, 38415 | Kreis- und Kegelschnittquerschnitt, Leitfläche | mittel |
| Randfläche | `surface.boundary`, Netz bis G2 nur in eine Richtung | 763, 35148, 35149 | beide Richtungen | mittel |
| Füllfläche | `surface.patch` G0 bis G4, `surface.tspline.fill` | 759, 29049, 35151, 38491 | Toleranzbericht | mittel |
| Offset mit veränderlichem Abstand | konstant, je Fläche in 34044 | 34044 | echte Veränderung über die Fläche | mittel, neu |
| Regelfläche, Extrapolation | `surface.ruled`, `surface.extend` | sehr viele, thocsmith | keine neue Lücke | läuft |
| Zusammenfügen und prüfen | `surface.stitch`, `inspect.continuity` nur innerhalb eines Körpers (`surface_analysis.rs:1637`) | 772 (Kommentar), 38491 | Übergang zwischen zwei unvernähten Flächen messen | hoch, neu |
| Heilen kleiner Winkelfehler | nur über Toleranz beim Vernähen | keins gefunden | ganz | mittel, neu |
| Kontrollpunkte | `surface.edit_face`, Forms-Ansicht | 33044, 37423, 37870, 40083 | Bedienung | hoch, läuft |
| Grad, Knoten | `surface.rebuild` mit Toleranz | 40083 nennt Knoten einfügen und entfernen | exaktes Einfügen, Graderhöhung | mittel |
| Exakte Umwandlung | PR 34892, `edit_face` mit `freeform` | 34062, 34892 | läuft | läuft |
| T-Spline | `surface.tspline*`, 16 Befehle | 446 und viele PRs | Abgrenzung zu Forms | hoch |
| Forms: Käfig | sehr weit, siehe `forms_prototype.rs` | 7577, 27963, 36897, 38902, 40182 | siehe Forms-Abschnitt | läuft |
| Forms: Übergang zu CAD | Finish mit Toleranz | 23996 | G1 an Sternpunkten | hoch |
| Struktur | Ordner in Zeitleiste und Browser, `named_selection.rs` | 37231, 37242 | Flächengruppen, veröffentlichte Referenzen, Eingang tauschen | hoch, neu |
| Analyse | Zebra, Kamm, Krümmung, Formschräge, Radius, Iso | 39290, 39291 | Abweichung Fläche zu Fläche als Farbkarte | mittel |
| Austausch | STEP, IGES: Körper und offene Flächen | 35301 (Import freier Kurven), 34069, 39396 | Export freier Kurven | hoch, neu |
