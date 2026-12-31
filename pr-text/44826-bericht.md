# Bericht: Hinweise zu PR 44826

Commit `d26c2a7f9bb2107fb4eb41409a57ebbf90171ced`, direkt auf `74d43d35d5468410be1a0cd4c698bf1245d43a40`, getrennt von 44920 und 44921. Er liegt auf dem Sitzungszweig `claude/serene-brahmagupta-3542pt`, nicht auf dem PR-Zweig. `main` ist nicht hineingemischt.

## Ergebnis je Hinweis

| Hinweis | Trifft zu | Was geändert wurde |
|---|---|---|
| 5100480031 zweite Gruppe nach geteilter Wand | ja | Findet sich die Gruppe nicht über die gespeicherten Namen, wird sie über die Bohrung gesucht, die ihre Namen jetzt am Modell finden (`Document::group_on_wall`). Eine Bohrung bleibt eine Gruppe. |
| 5100480040 Wechsel auf Zylindrizität nach geteilter Wand | ja | Ein Rahmen wechselt nur dann auf die einzelne Fläche, wenn ihr Name genau eine Fläche findet. Sonst bleibt er auf der Gruppe, Teil „Oberfläche", und kommt auch wieder zur Achse zurück. |
| 5100480054 Bezug auf Rand oder Wandteil | ja | Achse, Durchmesser, Wandflächen und Ränder einer Bohrung werden auf dieselbe Fläche zurückgeführt (`Document::round_wall_part`) und darüber verglichen. Ein Rand ohne ganze Bohrung bleibt nur sich selbst gleich. |
| 5100480065 Gruppe mit verlorener Fläche | ja | Ein Bezug, von dessen Gruppe eine Fläche fehlt, hat keine Form und keine Richtung mehr. Die Regel meldet „nicht prüfbar" statt eines falschen Winkelfehlers. |
| 5100480074 eigener Durchmesserbezug in `annotation.choices` | ja | Ohne genannte Bezüge wird je Toleranzart gegen das gefiltert, was sie toleriert, bei Position also gegen die Achse. Genannte Bezüge bleiben unverändert. |
| 5100480085 Position nach Rückgängig gesperrt | ja | Ob die Auswahl eine ganze Bohrung ist, wird auch bei jeder Modelländerung neu bestimmt, nicht nur bei neuer Auswahl. Das gilt ebenso für einen gespeicherten Rahmen ohne neue Auswahl. |
| 5100480025 Hilfetext zu Position | ja | Der Text nennt jetzt auch das Größenmaß zwischen ebenen Flächen. Geändert in Englisch, Deutsch und Spanisch; die übrigen Sprachen haben den Satz zur Achse noch nicht. |
| 5100480080 Abstandsrechnung im Test | ja | Der Test vergleicht jeden kopierten Punkt mit dem um 60 mm verschobenen Original. |
| 5100480090 Randsuche über das Netz im Test | ja | Der Test sucht den Rand über die exakte Kurvenart der Kante. |
| 5100480016 Zeile in `attribution/pending` | teils | War nicht im Auftrag. Die Prüfung verlangt die Zeile nicht, `AGENTS.md` und die Schwesterdatei `gdt-hole-axis.md` schon. Ich habe sie ergänzt. |

## Gelaufene Tests

Alle auf dem Stand dieses Commits, Linux, Profil `ci`, alle grün:

- `solidcraft-engine`: 220 Tests, darunter alle Tests der Zeichnungs- und Modell-GD&T, die Kopien von Komponenten, die Befehlsschemas und `hostile_params_never_panic`. Zwei Tests sind neu:
  - `a_datum_on_a_holes_rim_wall_or_diameter_is_the_hole_a_position_controls`: Bezug auf Rand, Wand, Durchmesser und beide Teile einer geteilten Wand, jeweils mit und ohne genannten Bezug.
  - `a_datum_on_a_hole_with_a_lost_face_judges_no_tolerance`: erst Winkelfehler, nach Verlust einer Fläche nicht prüfbar.
  - Erweitert ist `a_model_position_takes_a_boss_a_blind_hole_and_a_wall_of_several_faces` um eine neue Toleranz auf der später geteilten Wand und den Wechsel zu Zylindrizität und zurück.
- `solidcraft-ui-egui`: 120 Tests der GD&T-Werkzeuge in Modell und Zeichnung. `a_picked_hole_is_its_axis_for_position_and_a_surface_for_the_other_types` prüft jetzt auch Rückgängig bei offenem Werkzeug.
- `solidcraft-doc`: die ganze Suite, 3506 bestanden, 41 ignoriert wie auf `main`.
- Clippy mit `-D warnings` für `solidcraft-doc`, `-io`, `-engine`, `-ui-egui` und `-mcp`.
- Voller Testbau, nachgeholt am 31.12.: Clippy mit `--all-targets -D warnings` für `solidcraft-ui-egui` und `solidcraft-doc` ohne ausgelassene Testdateien. Bei `solidcraft-engine` reicht der Speicher für das ganze Testziel nicht. Dort hat `cargo check --tests` alle 876 Testdateien in drei Durchgängen je einmal übersetzt, ohne Fehler.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `licences`, `assets`, dazu rustfmt.

## Nicht gelaufen

- Die volle Engine- und Fenstersuite: übersetzt, aber nicht ausgeführt. Bei den Testläufen oben waren die übrigen Testdateien von `solidcraft-engine` und `solidcraft-ui-egui` ausgelassen. Clippy sah den Testcode der Engine nicht.
- Die neuen Tests liefen nicht gegen den alten Stand `74d43d35d5`. Dass sie dort fehlschlagen, folgt nur aus dem Lesen des Codes.
- Neue Bilder: es ändert sich nichts Sichtbares außer dem Hilfetext.

## Offene Punkte

- Das GD&T-Werkzeug der Zeichnung (`drawing_workspace/gdt.rs`) merkt sich „ganze Bohrung" ebenfalls nur bei der Auswahl. Das gehört nicht zu 44826 und ist hier nicht geändert und nicht nachgestellt.
- Wird eine geteilte Wand wieder zusammengefügt, findet eine Gruppe, die erst auf der geteilten Wand entstand, ihre Namen nicht mehr und müsste das als verloren melden. Das ist aus dem Code gelesen, nicht nachgestellt.
