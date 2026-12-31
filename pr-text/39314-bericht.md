# Bericht zu #39314

Arbeitszweig `work/39314`, Kopf `c6255a4c7695417d55d74fa3520b3301b751a05f`, enthalten in `claude/wizardly-dijkstra-mupgxu`. Der PR-Zweig `claude/pick-fields-one-rule` ist unverändert (`3dc24d227bbb5b146e96f434f11d6913a4ffc595`). An den sechs Vorgänger-PRs wurde nichts gepusht.

Eigene Commits nach den Merges:

- `a531939f574cd1a7efc780a371c46913467d3a51`: eine Prüfung für alle Wege, Zwecke der letzten Felder
- `c6255a4c7695417d55d74fa3520b3301b751a05f`: Free Move liest Frames mit der Umrechnung von Align

## Zuerst lesen: Fehler in PR 40162

Free Move liest dort eine Fläche des bewegten Teils an der falschen Stelle, wenn vorher schon ein Schritt gesetzt ist. Beispiel: Würfel 20 mm, 20 mm angehoben, Unterseite gewählt. Erwartet z = 20, gelesen z = 40 (die Oberseite). main hat den Fehler nicht. Behoben ist er in `c6255a4c7695417d55d74fa3520b3301b751a05f`, mit Test. Wird 40162 allein gemergt, ist der Fehler bis zum Merge von 45505 in main. Entscheidung nötig: 40162 erst zusammen mit 45505 mergen oder die Korrektur dort nachziehen.

## Merges und Konflikte mit main

| PR | Merge-Commit | Lösung |
|---|---|---|
| 40220 | `592ace2c2d1d3323f3f7609815d298e875ada007` | Zweck Frame von main steht neben den drei neuen Zwecken. Die Regel für 3D-Skizzenpunkte fragt `is_move_point` und behält die zwei Ausnahmen von main (`coordinates::pick_active`, `dialogs_weld::takes_points`). |
| 40221 | `d2b7aedd0fd43738a7e0efd322842a560f1fa098` | Die vorherige Auswahl behält die Regel von main für Kurven und Punkte fertiger Skizzen, der Rest fragt `field_takes`. Dieses fragt `axis_input_takes` von main. Beide Tests bleiben. |
| 40498 | `2b7b796430dcd659e9d7caf87942c69ece1067b8` | Nur Kommentar und Ausnahmeliste im Feldertest. |
| 40499 | `edb033a447eed63850dfc3650458a3740bd2f2e0` | `JOINT_ORIGINS` behält das Bit von main. Die Regel für 3D-Skizzenpunkte gilt auch für `ORIGIN_POINTS`. |
| 40150 | `8223ad43751f93144eaaa3d6ec13648794e43b34` | Der Schritt zum nächsten Feld schaut nach dem Pick auf das aktive Feld und behält `attachment_pick` von main. `Hit::JointOrigin` steht neben `CutEdge` und `CutVertex`. |
| 40162 | `b32e47f6182e99fec1b42564fe30a00c000c67e2` | `dialogs_move::handles` von main. `goes_along` ist die eine Funktion für „bewegt sich mit" und zählt Create Copy mit. Kernel und Blech von main. |

## Punkte aus dem Issue

- [x] Zweck an `SelInput` mit Konstruktoren. Neu: `move_point`, `alignment`.
- [x] Keine Vergleiche ganzer Artenlisten mehr in Tools. Reine Mengen vergleicht nur `Objects::of` in `selection.rs`. Eine Suche nach `accept ==` und `accept !=` im Produktcode ist leer.
- [x] Eine Funktion für Zeiger, Klick, vorherige Auswahl und Rechteck: `dialogs/field_takes.rs`.
- [x] Move/Copys Punktfelder laufen über `move_point`.
- [x] Achsfeld nimmt aus einem Rechteck keine Kante ohne Achse mehr.
- [x] Punktfeld nimmt eine vorher gewählte Kreiskante als Mittelpunkt (Offset Plane, Through point).
- [x] Abweichungsliste von sechs auf einen begründeten Fall gekürzt: Ein vorher gewählter Skizzenpunkt bleibt in einem Feld „Ort auf Fläche" der Punkt, weil Insert Hardware darauf baut. Mein erster Versuch, ihn abzulehnen, brach genau diesen Test.
- [x] Align, Free Move und Joint: gleiches Frame-Feld, gleiche Picks.
- [x] Klick auf Komponente oder benannten Joint Origin im Browser wirkt in allen dreien, dazu in From und To.
- [x] Eine Umrechnung vom Pick zum Frame: `pick_frame`. Joint behält seinen Bezug aufs Modell, ein Test prüft die gleiche Lage.
- [x] Cam-Spitze: nur noch ein Feld.
- [x] Feldertest: Er erreichte sechs Befehle nicht, deren Fenster erst `start` öffnet (`solid.press_pull`, `timeline.delete`, vier Exporte). Ergänzt, ebenso das Origin-Feld eines Attachments. Nicht erreichbar in der Testumgebung: `parts.library` und `parts.fastener` (kein Dialog), die drei Slicer- und App-Befehle (melden dort, dass sie die Desktop-App brauchen). Ausnahmen 32 statt 33.

198 Aufrufe von `SelInput::new(` bleiben. Die meisten sind echte Mengen. Bewusst ohne Zweck: Punktfelder der Konstruktionswerkzeuge (nehmen auch Scanpunkte), Linien in Rotate Member, Move Along Direction (nur gerade Modellkanten), Transform Face Point (nur angebotene Punkte), Platzierung der Grundkörper, Modellnotizen, Mehrfachpunkte der Flächenwerkzeuge, Origin in Scan Align.

## Weitere Änderungen im Verhalten

- Align für Körper: From und To lehnen eine Skizzenlinie ab. Align konnte sie nie auswerten.
- Free Move: Z einer runden Kante zeigt aus dem Material heraus wie in Align und Joint.

## Offene Fragen an die Maintainer

- Gerade Kante als Frame: Align dreht zur Fläche neben der Kante, Joint und Free Move entlang der Kante. Die Position ist gleich. Angleichen würde heutiges Verhalten ändern, deshalb nicht gemacht.
- Pivot in Rotate und Free Move nimmt keine Komponente aus dem Browser, weil der Klick dort wählt, was bewegt wird.

## Gelaufen auf `c6255a4c7695417d55d74fa3520b3301b751a05f`

- `solidcraft-ui-egui`, alle: 14143 bestanden, 0 rot, 61 ignoriert
- `solidcraft-doc`, alle: 3647 bestanden, 0 rot, 41 ignoriert
- `solidcraft-engine` Bibliothek (align, features_more, schema, construct, joint, occurrence_move): 2110 bestanden, 0 rot, 8 ignoriert. Ein erster Lauf bei voller Platte hatte 28 rote Tests, der Lauf mit freiem Platz keinen.
- `solidcraft-engine` Integration (align, construct, joint, schema, occurrence_move): 1151 bestanden, 0 rot
- Testbau des ganzen Workspace, Clippy für `solidcraft-ui-egui`, `solidcraft-engine` und `solidcraft-doc` mit allen Targets, wasm32, fmt, lists, layers, app-geometry, mesh-decisions, ui-containers, ui-modules, skills, assets, icons, i18n, licences, format-pending: sauber
- Rot vor der Änderung belegt: Rechteck über Achsfeld, Kreiskante vor Offset Plane, Skizzenlinie in Align, Fläche in Free Move nach einem Schritt

## Nicht geprüft

- `git merge-tree` gegen 39784, 39619 und 39886: Die Köpfe liegen nicht auf dem Fork, das Hauptrepository ist von hier nicht erreichbar.
- #38451 und die Prüfkommentare von bherbruck in den sechs PRs: aus demselben Grund nicht gelesen.
- Restliche Engine-Tests. Meine beiden Commits ändern Engine und Doc nicht, nur die Merges tun das.
- Keine Bilder, da sich kein Fenster im Aussehen ändert. Bedient wurde die laufende App nicht, nur über Tests.
