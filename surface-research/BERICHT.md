# 3D-Skizzen, Flächen, Forms und NURBS: was SolidCraft noch fehlt

Stand 25.12.2026. Grundlage ist Upstream-`main` bei `0b976da3bc` (Version 0.72.0) und die Issue-Texte vom Branch `claude/surface-issue-text`.

## Das Wichtigste

- **Die Werkzeuge sind größtenteils da.** Von den 15 Punkten der alten Flächenliste (#772) sind mindestens 10 geschlossen, vier weitere sind offen, aber im Code weitgehend erledigt. `docs/features.md` zeigt das nicht, dort fehlen unter anderem T-spline Surface, Edit Face, Rebuild und die 3D Blend Curve.
- **Es fehlt das Zusammenspiel.** Drei Lücken bremsen am meisten: Eine Naht zwischen zwei Flächenkörpern lässt sich vor dem Zusammenfügen nicht messen (neu-01). Krümmungsstetigkeit auf allen vier Seiten geht in Boundary nicht (neu-03). Eine Eingangsfläche lässt sich nicht für alle Folgeschritte auf einmal tauschen (neu-04).
- **3D-Skizzen sind im Befehl weiter als im Fenster.** Zeichnen ohne Einrasten landet auf XY, das Bemaßungswerkzeug nimmt 3D-Linien nicht an, es gibt kein Manipulatorkreuz. Dafür gibt es schon Issues, deshalb kein neues.
- **Drei Freiform-Systeme laufen nebeneinander**: Forms, T-spline Surface und Edit Face. Keines ist überflüssig, aber niemand erklärt, wann man welches nimmt. Dazu gibt es einen Kommentar zu #7577.
- Ergebnis: 12 neue Issues, 11 Kommentare, ein Sammel-Issue.

## Wie geprüft wurde

- **Skill:** `solidcraft-persoenlich:solidcraft-industry-research` war geladen und wurde benutzt.
- **SolidCraft:** nur Code und Texte gelesen, **nichts ausgeführt**. Es gibt hier keine fertige CLI, der Zugriff auf die Release-Dateien war gesperrt (403), und volle Builds waren ausgeschlossen. „Vorhanden" heißt also: Befehl und Parameter stehen im Code. Ob das Ergebnis geometrisch gut ist, ist damit nicht gesagt.
- **Zahlen:** Alle Abnahmewerte sind von Hand oder mit einem kleinen Skript nachgerechnet. Sie beschreiben das Soll, kein gemessenes Verhalten.
- **Issues:** Gesucht wurde in den 585 offenen und 43 geschlossenen Texten und in der Titelliste. Was dort nicht steht, konnte ich nicht sehen. #25678 kenne ich nur aus Titel und Verweisen.
- **scx:** In den Titeln dort habe ich kein Issue zu Flächen oder Drahtgeometrie gefunden. Nur die Titel wurden geprüft.

### Quellenlage je Programm

| Programm | Was ich öffnen konnte | Belastbarkeit |
|---|---|---|
| Onshape | offizielle Hilfe, alle verwendeten Seiten | gut |
| Fusion | offizielle Hilfe über `cloudhelp` | gut, aber nicht jeder Befehl geprüft |
| Alias | offizielle Hilfe, teils ältere Jahrgänge (2014 bis 2026) | gut für die Funktion, Jahrgang beachten |
| CATIA | `help.3ds.com` gesperrt (403). Geöffnet habe ich eine **inoffizielle Kopie** der alten V5-Hilfe auf `catiadoc.free.fr` | zeigt, was V5 schon konnte. Kein Beleg für den heutigen Stand oder 3DEXPERIENCE |
| SolidWorks | `help.solidworks.com` gesperrt (403), nur Auszüge aus der Suche | schwach, im Text mit (A) markiert |
| NX | `docs.sw.siemens.com` nicht lesbar, nur ein Blogbeitrag geöffnet und Auszüge gesehen | schwach, im Text mit (A) markiert |

Zu Imagine & Shape habe ich nichts Offizielles öffnen können. Eine leere Stelle bei CATIA, NX oder SolidWorks heißt „nicht belegt", nicht „kann es nicht".

## Vergleich je Teilaufgabe

Priorität: **1** bricht den durchgängigen Ablauf, **2** spart viel Umweg, **3** nützlich.

### 3D-Skizze

| Teilaufgabe | Andere Programme | SolidCraft auf `main` | Issue oder PR | Lücke | Prio | Wo |
|---|---|---|---|---|---|---|
| Ohne Ebene starten, frei zeichnen | Fusion zeichnet [3D in jeder Skizze][f3d], Onshape hat die [Routing Curve][oroute] mit Manipulator | teilweise: `sketch.create3d` (`sketch_3d.rs:47`), Linie, Bogen, Splines. Kein Platz im Menüband, freie Klicks landen auf XY | #19426 (Plan steht), #17140, #11935, #24500, #29823 | Umsetzung | 1 | App |
| Bedingungen und Maße im Raum | nicht vertieft | teilweise: rund 20 Arten in `wire_solve.rs:265`, seit #39080 auch Durchmesser und Bogenlänge | #25977 (PR #26013), #10608, #32686 bis #32690 | Maße im Fenster, Symmetrie, Fläche als Träger | 1 | App |
| Schnittkurve | [Fusion][fint] | vorhanden: `sketch.intersection_curve` (`sketch_project.rs:64`) | #36473 für die Auswahl | keine | | |
| Projektion entlang Richtung | [Onshape][oproj]: Richtung oder Normale | teilweise: eine Fläche, Richtung Skizze oder Kurve | #34067, #36473 (Max) | Normale, 3D-Quellen, mehrere Flächen | 2 | App |
| Kurve aus zwei Ansichten | [Onshape][oproj], [CATIA V5][ccomb], NX und SolidWorks (A) | Umweg: ein Kurvenpaar je Aufruf | keins | ganze Züge, eigene Richtung | 1 | beide, **neu-02** |
| Parallelkurve auf Fläche | [Onshape][ooff]: geodätisch oder euklidisch | vorhanden: `surface.offset_curve` auf einer Fläche | #34046, #34047, #35318, #37082 | über Kanten hinweg | 2 | Kern |
| Parallelkurve frei im Raum | CATIA V5 nennt „3D Curve Offset" im [Inhalt][cgsd] | fehlt nach Prüfung | keins | selten gebraucht | 3 | kein Issue vorgeschlagen |
| Schraubenlinie | [Onshape][ohelix]: Zylinder, Kegel, Achse, Kreiskante | teilweise: nur auf Zylinder oder Kegel (`sketch_helix.rs:24`). `sketch.equation_curve` als Umweg | #38223, #20690 | Achse ohne Fläche, veränderliche Steigung | 3 | App |
| Verbindungskurve | [Onshape][obridge] G0 bis G3, [CATIA V5][cgsd] | vorhanden: `sketch.blend_curve3d` G1 bis G4, folgt den Kurven (`sketch_3d.rs:86`) | #7831 weitgehend erfüllt | keine, Kommentar | | |
| Trimmen, Verlängern | [Onshape][otrim] bis Fläche oder Ebene | teilweise: nur 3D-Linien und Bögen (`wire_modify.rs:152`) | #25678 | Splines, Ziel Fläche oder Ebene | 2 | App |
| Spiegeln, Muster | nicht vertieft | Spiegeln in Arbeit, Muster nur 2D | #32686, PR #39555 | Muster | 3 | App |
| Glätten, Neuaufbau | [Onshape][oedit], [Alias][arebc], [CATIA V5][csmooth] | teilweise, 2D in Prüfung | PR #34994, #34065, #34995 bis #34997 | mehrere Kurven zu einer | 2 | Kern, Kommentar zu #34065 |
| Krümmungskamm, kleinster Radius | [Onshape][oana] | fehlt für 3D-Kurven (`sketch_inspect.rs:225`, `:601`), vorhanden für 2D, Kanten, Flächen | #770 am Rand | 3D-Kurven | 2 | App, **neu-06** |
| Kurve gleicher Formschräge | [Onshape][oiso], [CATIA V5][crefl] | fehlt nach Prüfung | #31177 geschlossen | ganze Funktion | 3 | Kern, **neu-10** |

### Flächen erzeugen

| Teilaufgabe | Andere Programme | SolidCraft auf `main` | Issue oder PR | Lücke | Prio | Wo |
|---|---|---|---|---|---|---|
| Ziehen, Drehen | nicht vertieft | vorhanden (`surface.rs:86`, `:92`) | #40083 | Optionen im Fenster | 3 | App |
| Sweep | [Onshape][osweep]: Profil an Flächen oder Richtung binden. [CATIA V5][csweep]: Bezugsfläche mit Winkel, zwei Leitkurven, Linie, Kreis, Kegelschnitt | teilweise: drei Ausrichtungen, Drehung, Skalierung, 1 bis 2 Leitkurven | #37110, #14313 | Bezugsfläche. Eingebaute Kreis- und Kegelschnittprofile | 2 | Kern, **neu-09** |
| Loft | [Onshape][oloft], [Fusion][floft] mit Stetigkeit und Führungen | teilweise: G0 bis G3 an beiden Enden, aber Führungen nur bei G0 | PR #34436, PR #36096, #38415, #37110 | in Arbeit | 1 | Kern |
| Randfläche | [Onshape][obound]: Bedingungen in U und V | teilweise: G2 nur in einer Richtung (`boundary_network.rs:222`) | #35148, #35149 für geschlossene Kurven | G2 auf allen Seiten | 1 | Kern, **neu-03** |
| Füllfläche | [Fusion][fpatch] G0 bis G2 je Kante mit inneren Führungen, [Onshape][ofill], SolidWorks (A) mit Zwangskurven | teilweise: G0 bis G4 je Kante, bis 64 Punkte | #759, #38491, #11672, #16579 | innere Kurven | 2 | Kern, Kommentar zu #759 |
| Bedingung an der Spiegelebene | Onshape kann bei [Fill][ofill] an Skizzenkanten eine Tangente ohne Nachbarfläche setzen | teilweise: Loft ja, Patch, Boundary und Match nein | keins | Spiegelebene als Nachbar | 2 | beide, **neu-07** |
| Verbindungsfläche | [Alias][arail] mit Stetigkeit je Rand (Rail Surface) | vorhanden: `surface.blend` G0 bis G3 | #40083 | Optionen im Fenster | 3 | App |
| Offset | [Fusion][foff] und [Onshape][ooffs] mit einem Abstand. [CATIA V5][cvar] mit mehreren Abständen in einem Schritt, [NX 11][nx11] variable Dicke | teilweise: ein Abstand (`surface.rs:110`) | #34044, #35564, #32919 | Verlauf innerhalb einer Fläche | 3 | Kern, **neu-11** |
| Regelfläche, Extrapolation | [Fusion Extend][fext], CATIA V5 | vorhanden (`surface.rs:128`, `:74`) | #40083 | Optionen im Fenster | 3 | App |

### Flächen bearbeiten

| Teilaufgabe | Andere Programme | SolidCraft auf `main` | Issue oder PR | Lücke | Prio | Wo |
|---|---|---|---|---|---|---|
| Zusammenfügen, Trennen, Trimmen | alle belegten | vorhanden, auch gegenseitig | #37083 (PR #37571) | 3D-Kurven als Schnitt, in Arbeit | 2 | App |
| Heilen kleiner Lücken und Winkel | [CATIA V5][cheal] | teilweise: Toleranz in Stitch, `inspect.repair` für importierte Teile nicht vertieft | keins | kleine Winkelfehler glätten | 3 | Kern, erst nach neu-01 |
| Rand verschieben | [Onshape][omove] | vorhanden: Extend mit natürlich, tangential, Krümmung, bis Ziel | keins nötig | keine | | |
| Kontrollpunkte | Onshape nur für [Kurven][oedit] geprüft | vorhanden: `surface.edit_face` mit Zeile, Spalte, Bereich, Ausdruck (`edit_face.rs:36`) | #37423, PR #33044 | Abfall im Befehl, gespiegelte Züge | 2 | App, Kommentar zu #37423 |
| Grad, Knoten, Neuaufbau | [Alias][arebs]: Grad 1 bis 9, Spannen | vorhanden: `surface.rebuild` ohne Fenster | #40083, #34063 | Fenster, Knoten einfügen als eigener Schritt | 2 | App |
| Angleichen | Alias (Match nicht geöffnet) | teilweise: eine Kette, G1 bis G3 | #34058, #36287 (PR #36298) | in Arbeit | 1 | Kern |
| Exakt in NURBS | nicht vertieft | in Prüfung | PR #34892, #34890 | keine neue | 2 | Kern |

### Forms, Struktur, Prüfen, Austausch

| Teilaufgabe | Andere Programme | SolidCraft auf `main` | Issue oder PR | Lücke | Prio | Wo |
|---|---|---|---|---|---|---|
| Käfig, Symmetrie, scharfe Kanten | [Fusion][fedge] | vorhanden: `form.*`, „experimental" | #7577, #27963, PR #40182, PR #38902 | Bedienung | 2 | App |
| Glatte Nähte nach Finish | nicht vertieft | teilweise: Knick bis etwa 16 bis 19° an Sternpunkten, laut #23996 gemessen | #23996, Plan in zwei Schritten | in Arbeit | 1 | Kern |
| CAD zu Form | [Fusion Convert][fconv]: Flächen zu T-Spline, Netz zu T-Spline | teilweise: eine Fläche | keins | mehrere Flächen | 3 | Kommentar zu #7577 |
| Rückweg und Historie | [Fusion][futil] | vorhanden: Quelle bleibt erhalten, laut `docs/forms.md` | #7577 | Abnahme mit Folgeschritten | 2 | App |
| Hybridmodell, Gruppen | [Onshape][ocomp]: Teile, Flächen, Kurven als Gruppe | teilweise: Ordner in Zeitleiste und Browser, Kurven nur in Skizzen | #37231, #37242 | getrennte Anzeige | 2 | App |
| Veröffentlichte Referenzen | nicht belegt | fehlt: benannte Auswahl nur zum Auswählen (`named_selection.rs:31`) | keins | als Eingang von Features | 2 | App, **neu-08** |
| Eingang austauschen | [CATIA V5][crepl] „Replace" für alles, was darauf aufbaut | teilweise: `sketch.replace`, je Feature `timeline.redefine` | keins | in einem Schritt, mit Vorschau | 1 | App, **neu-04** |
| Naht zwischen Flächen | [Alias][acheck], [CATIA V5][cconn] | fehlt für zwei Körper (`surface_analysis.rs:1637`), vorhanden in einem Körper bis G4 | #770 | Naht vor dem Zusammenfügen | 1 | beide, **neu-01** |
| Zebra, Isophoten | [Fusion][fzeb] mit feststehenden Streifen, [Onshape][ozeb] | teilweise: Zebra | #39291 (Max) | Muster, schon beschrieben | 3 | App |
| Abweichung | [Onshape][odev]: kleinste und größte zwischen Kurvenzügen oder Flächen | teilweise: Zahlen ja, Farbe nur für ganze Flächen (`compare.rs:27`) | #39290 (Max) am Rand | Farbverlauf, Kurven | 3 | App, **neu-12** |
| Formschräge, Dicke, Radien | nicht vertieft | vorhanden | #39290 (Max) | Wert am Zeiger | 2 | App |
| Offene Flächen in STEP, IGES | nicht vertieft | vorhanden. Die Tabelle in `files.md` nennt für IGES nur Volumenkörper | | Handbuch korrigieren | 3 | Doku |
| Kurven lesen | nicht vertieft | fehlt, meldet es aber | #35301 | Umsetzung | 2 | Kern, Kommentar |
| Kurven schreiben | nicht vertieft | fehlt nach Prüfung | keins | ganze Funktion | 2 | Kern, **neu-05** |
| Forms über STEP | nicht geprüft | die fertigen CAD-Flächen gehen hinaus, der Käfig nicht. Käfig nur als `.blend` | | bewusst so lassen, STEP hat dafür kein gängiges Gegenstück | | |

### Modell, Fenster, Befehl, Speicherung, Austausch

| Bereich | Modell | Fenster | CLI und MCP | Speicherung | Austausch |
|---|---|---|---|---|---|
| 3D-Skizze | gut | schwächste Stelle | gut | als Skizze | fehlt in beide Richtungen |
| Flächen erzeugen | gut, G2 und Führungen lückenhaft | 28 Optionen fehlen laut #40083 | vollständig | als Feature | Flächen ja |
| Flächen bearbeiten | gut | Rebuild, Edit Face und From Net ohne eigenes Fenster | vollständig | als Feature | Flächen ja |
| Forms | gut, Nähte offen | umfangreich, noch roh | vorhanden | Quelle bleibt | nur das Ergebnis |
| Prüfen | in einem Körper gut | vorhanden | teils ohne Messwerte (#39290) | nur Ansicht | entfällt |
| Struktur | Verweise je Feature | keine Gesamtsicht | keine Gesamtsicht | Namen ja, Verknüpfung nein | Namen in STEP |

## Der durchgängige Ablauf

1. **Raumkurve.** Skizze mit „3D Sketch" beginnen, ohne Ebene. Zwei Ansichten zeichnen und mit **Intersection Curve** zu einer Kurve verbinden (neu-02). Kamm einschalten (neu-06).
2. **Flächen.** Loft, Boundary und Sweep nehmen die Kurven mit denselben Auswahlfeldern wie heute. Je Rand steht dieselbe Liste: Position, Tangent, Curvature, dazu Mirror plane (neu-07).
3. **Nähte prüfen.** Continuity Analysis mit zwei Körpern (neu-01). Eine schlechte Naht führt zurück in das Feature, dessen Rand sie ist.
4. **Zusammenfügen.** Trim, Stitch, Thicken wie heute.
5. **Weiter als Volumenkörper.** Verrundung, Bohrungen, Schale. Benannte Kanten bleiben über Änderungen erhalten (neu-08).
6. **Zurück.** Kurve ändern: Alles folgt. Fläche tauschen: Replace Input zeigt vorher, was folgt und was eine neue Auswahl braucht (neu-04). Eine Fläche frei nachformen: Convert to Freeform.
7. **Hinaus und herein.** STEP mit Körpern, offenen Flächen und Kurven (neu-05, #35301).

Es braucht dafür keinen neuen Arbeitsbereich und keinen Knopf in der Titelleiste. Zehn der zwölf neuen Punkte sind Optionen vorhandener Werkzeuge. Eigene Befehle sind nur Replace Input (Kontextmenü) und Draft Angle Curve (neben Isoparametric Curve).

**Gegenargument:** Man könnte Flächen, 3D-Skizze und Forms auch in einer eigenen Umgebung bündeln, wie andere Programme es tun. Neulinge fänden die Werkzeuge dann leichter. Dagegen spricht, dass die Maintainer das ausschließen und dass der Wechsel zwischen Fläche und Körper dann Klicks kostet.

## Reihenfolge und Umgebung

| Schritt | Paket | Voraussetzung | Umgebung | Warum |
|---|---|---|---|---|
| 1 | **neu-06** Kamm für 3D-Kurven | keine | Cloud | klein, reine Logik, Zahlen von Hand prüfbar. Guter erster PR |
| 2 | **neu-01** Naht zwischen Körpern | kurze Abstimmung mit #36297 | Cloud, Bild lokal | Messung ist headless prüfbar, Farben im Fenster lokal ansehen |
| 3 | **neu-02** Kurve aus zwei Ansichten | keine, Auswahl wie in #36473 | Cloud, Bedienung lokal | baut auf vorhandenem Schnitt auf |
| 4 | **neu-05** Kurven schreiben | gemeinsame Testdatei mit #35301 | Cloud | nur Dateien |
| 5 | **neu-04** Eingang austauschen | Entscheidung zum Abgleich nach Namen | lokal | viel Oberfläche, große Beispieldesigns |
| 6 | **neu-08** Benannte Geometrie | Entscheidung zum Dateiformat | Cloud, dann lokal | Format und Rebuild headless, Auswahlfeld lokal |
| 7 | **neu-03** G2 auf allen Seiten | Kern, klären ob `solidcore` oder scx | Cloud | Mathematik mit Tests, aber lange Builds |
| 8 | **neu-07**, **neu-09**, **neu-11** | wie 7, neu-11 nach #34044 | Cloud | Kern |
| 9 | **neu-10**, **neu-12** | keine | Cloud, neu-12 mit Grafik lokal | unabhängig |

**Gleichzeitig möglich:** neu-01, neu-05, neu-06 und neu-10. neu-02 und neu-06 berühren verschiedene Dateien. Nicht gleichzeitig: neu-04 mit neu-08 (beide an den Verweisen), neu-03 mit neu-07 (beide an den Randbedingungen von Boundary).

**App oder Kern:** Mathematik gehört in den Kern. Der neue Kern ist `tangency-labs/scx`, der `solidcore` ablöst. Für neu-03, neu-07, neu-09, neu-10 und neu-11 sollte vor dem ersten Code feststehen, in welchem der beiden sie landen, sonst wird die Arbeit doppelt gemacht.

## Übersicht der Texte

Platzhalter vor dem Veröffentlichen ersetzen: `NEW-01` bis `NEW-12` durch die Nummern der neuen Issues, `OVERVIEW` durch die Nummer des Sammel-Issues. Also zuerst die Issues anlegen, dann das Sammel-Issue, dann die Kommentare. Unmittelbar davor den Stand der Issues noch einmal prüfen.

| Rang | Kommentar | Neuer Inhalt |
|---|---|---|
| 1 | #772 | Stand jedes Punkts der Liste, was jetzt zählt |
| 2 | #770 | erledigt, zwei Reste mit eigenen Issues |
| 3 | #37423 | zwei von drei Wünschen sind schon auf `main` |
| 4 | #759 | es fehlen nur noch innere Kurven, mit Prüfwerten |
| 5 | #35301 | Meldung ist da, Vorschlag für den Import als 3D-Skizze |
| 6 | #7577 | welches Freiform-Werkzeug wofür, drei Lücken |
| 7 | #7831 | Wunsch wirkt erfüllt, Rückfrage |
| 8 | #34065 | mehrere Kurven zu einer |
| 9 | #7254 | Stand der vier Anforderungen |
| 10 | #40083 | Platz für kommende Optionen, Antwort auf zwei Fragen |
| 11 | #32688 | Teil 1 ist durch #39080 erledigt, Prüfwerte für den Rest |

## Offene Fragen mit Empfehlung

1. **Sammel-Issue neu, oder als Kommentar in #772?** #772 deckt nur die Flächenwerkzeuge ab und gehört jemand anderem. Kein bestehendes Issue verbindet 3D-Skizze, Flächen, Forms und Austausch. Empfehlung: neues Sammel-Issue. Wenn die Maintainer das als Dopplung sehen, passt der Text auch als Kommentar in #772.
2. **`solidcore` oder scx für die Kernpunkte?** Empfehlung: im Sammel-Issue fragen, bevor jemand neu-03 beginnt. neu-01, neu-02, neu-04, neu-06 und neu-08 müssen darauf nicht warten.
3. **Verknüpfte benannte Auswahl im Dateiformat (neu-08)?** Empfehlung: nur Kanten und Flächen eines Körpers, beim Löschen in normale Auswahl umwandeln.
4. **Wie weit darf Replace Input selbst zuordnen (neu-04)?** Empfehlung: nur bei eindeutigem Treffer, sonst fragen.
5. **Alle 12 auf einmal veröffentlichen?** Empfehlung: neu-01 bis neu-06 mit dem Sammel-Issue, den Rest nach der ersten Reaktion. Die Kommentare zu #772, #770 und #32688 können sofort.
6. **Kommentar zu #7577 oder ins Handbuch?** Empfehlung: erst Kommentar, bei Zustimmung als kleiner Doku-PR. Dazu gehört auch die Korrektur der IGES-Zeile in `docs/book/src/guide/files.md`.

## Eigene Entscheidungen

- Kein PR und nichts auf GitHub außer dem Branch, wie beauftragt.
- Keine CLI-Läufe, siehe oben. Vor dem Veröffentlichen lohnt ein kurzer Lauf mit einem aktuellen Release für neu-01, neu-02, neu-03 und neu-06, weil dort eine Ablehnung behauptet wird.
- Ohne eigenes Issue gelassen: freie 3D-Parallelkurve, Heilen von Winkelfehlern, Muster in 3D, eingebaute Kegelschnittprofile, mehrere Flächen zu einem Käfig. Der Nutzen ist kleiner, und die Zahl sollte begrenzt bleiben.
- Die Befehlsnamen und Parameter in den Beispielen sind Vorschläge.

## Startprompt für ein Paket

> Arbeite an [Issue-Link, Thema] in tangency-labs/solidcraft über den Fork maxwxyz/solidcraft. Lies AGENTS.md und die passenden Skills. Prüfe zuerst, ob inzwischen ein PR oder Claim existiert und ob die im Issue genannten Fundstellen (Stand 0b976da3bc) auf aktuellem `main` noch stimmen. Reproduziere den heutigen Stand mit einem kleinen CLI-Skript. Setze nur dieses Paket um, mit den Abnahmewerten aus dem Issue als Tests in den vorhandenen Testdateien. Geometrie gehört in den Kern, die Bedienung nutzt vorhandene Felder. Prüfe mit `cargo xtask ci`. Veröffentliche nichts ohne Freigabe. Melde am Ende Commit, Messwerte, Bilder und offene Punkte.

Für neu-06 zusätzlich: „Beginne bei `pick_teeth` in `crates/engine/src/cmd/sketch_inspect.rs`. Der Kamm für Körperkanten rechnet schon im Raum." Für neu-01: „Beginne bei `seam_diagnostics` in `crates/kernel-solidcore/src/continuity.rs` und stimme die Messung mit #36297 ab."

## Quellen

Geöffnet, offiziell: Onshape, Autodesk (Fusion, Alias), Siemens-Blog. Geöffnet, inoffizielle Kopie: CATIA V5.
Nur als Suchauszug gesehen (A): SolidWorks [Projected Curve](https://help.solidworks.com/2024/english/SolidWorks/sldworks/hidd_dve_proj_sketch.htm) und [Fill Surface](https://help.solidworks.com/2023/English/solidworks/sldworks/HIDD_FEAT_FILL_SURFACE.htm). Für NX der CombinedProjection-Builder in der NXOpen-Referenz.
Nicht zu öffnen: `help.solidworks.com` (403), `help.3ds.com` (403), `docs.sw.siemens.com` (404), `docs.plm.automation.siemens.com` (403).

[f3d]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Sketch/files/SKT-3D-SKETCH.htm
[fint]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Sketch/files/SKT-INTERSECTION-CURVE.htm
[fpatch]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Patch/files/SFC-PATCH.htm
[floft]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Patch/files/SFC-REF-LOFT-DLG.htm
[foff]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Patch/files/SFC-OFFSET.htm
[fext]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Patch/files/SFC-EXTEND.htm
[fzeb]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Model/files/GUID-3F8BA6D3-5DF2-49FA-BE7D-8CCEF718C795.htm
[futil]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Sculpt/files/FRM-UTILITIES.htm
[fconv]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Sculpt/files/GUID-05F58BC6-C2E8-4965-8CA8-E370CED415A5.htm
[fedge]: https://help.autodesk.com/cloudhelp/ENU/Fusion-Sculpt/files/GUID-54E0CE6E-3B42-4138-AA61-D52E4FF1D116.htm
[acheck]: https://help.autodesk.com/cloudhelp/2015/ENU/Alias-Modeling/files/Check_the_deviation_and_continuity_on_surface_edges.htm
[arebs]: https://help.autodesk.com/cloudhelp/2014/ENU/Alias/files/SurfaceEditReuildsurface.htm
[arebc]: https://help.autodesk.com/cloudhelp/2018/ENU/Alias-Reference/files/GUID-4962BF7E-19E6-4B1C-8D3D-C61370EF903A.htm
[arail]: https://help.autodesk.com/cloudhelp/2020/ENU/Alias-Reference/files/GUID-C4F46F9E-6B57-4012-A4D5-2D74719F8322.htm
[oproj]: https://cad.onshape.com/help/Content/PartStudio/projected_curve.htm
[obridge]: https://cad.onshape.com/help/Content/PartStudio/bridging_curve.htm
[oedit]: https://cad.onshape.com/help/Content/PartStudio/edit_curve.htm
[ooff]: https://cad.onshape.com/help/Content/PartStudio/offset_curve.htm
[oiso]: https://cad.onshape.com/help/Content/PartStudio/isocline.htm
[oroute]: https://cad.onshape.com/help/Content/PartStudio/routing_curve.htm
[ohelix]: https://cad.onshape.com/help/Content/PartStudio/helix.htm
[otrim]: https://cad.onshape.com/help/Content/PartStudio/trim_curve.htm
[obound]: https://cad.onshape.com/help/Content/PartStudio/boundary_surface.htm
[ofill]: https://cad.onshape.com/help/Content/PartStudio/fill.htm
[oloft]: https://cad.onshape.com/help/Content/PartStudio/loft.htm
[osweep]: https://cad.onshape.com/help/Content/PartStudio/sweep.htm
[ooffs]: https://cad.onshape.com/help/Content/PartStudio/offset_surface.htm
[omove]: https://cad.onshape.com/help/Content/PartStudio/move_boundary.htm
[ocomp]: https://cad.onshape.com/help/Content/PartStudio/composite_part.htm
[odev]: https://cad.onshape.com/help/Content/View/deviation_analysis.htm
[oana]: https://cad.onshape.com/help/Content/View/curve_surface_analysis.htm
[ozeb]: https://cad.onshape.com/help/Content/View/zebra_stripes.htm
[nx11]: https://blogs.sw.siemens.com/nx-design/whats-new-in-nx-11-for-design-engineering
[cgsd]: http://catiadoc.free.fr/online/sdgug_C2/sdgugbt0100.htm
[ccomb]: http://catiadoc.free.fr/online/cfyug_C2/cfyugcombinedcurves.htm
[crefl]: http://catiadoc.free.fr/online/sdgug_C2/sdgugbt0118.htm
[csmooth]: http://catiadoc.free.fr/online/sdgug_C2/sdgugbt0325.htm
[csweep]: http://catiadoc.free.fr/online/sdgug_C2/sdgugbt0205.htm
[cvar]: http://catiadoc.free.fr/online/sdgug_C2/sdgugbt0202.htm
[cheal]: http://catiadoc.free.fr/online/sdgug_C2/sdgugbt0321.htm
[crepl]: http://catiadoc.free.fr/online/cfyug_C2/cfyugreplace.htm
[cconn]: http://catiadoc.free.fr/online/cfyugfss_C2/cfyugfssut0302.htm
