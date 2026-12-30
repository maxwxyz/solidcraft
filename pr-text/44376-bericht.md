# Bericht zu PR 44376 (#44140): dreizehn Bot-Hinweise

**Stand 30.12., zweite Runde:** Alle dreizehn Hinweise sind bearbeitet. Zwölf stehen als `5f2669ddd8` auf dem PR. Der letzte, 5094704286 (Antwort 5095823014 des Bots), ist mit einem eigenen Commit behoben, der noch zu übernehmen ist:

`ca752fbc6797a25237e9a3d245b0d77f3867ac3c`, direkt auf `5f2669ddd87d8293343721d19ba567644e3da3d8`, ohne main. Autor und Committer sind die noreply-Adresse von maxwxyz. Er trägt die Zeile `Claude-Session`, weil diese Sitzung sie setzen muss. Beim Übernehmen kann sie weg.

Alles ab „Commit:“ weiter unten beschreibt die erste Runde.

## Zweite Runde: 5094704286

**Was jetzt gilt**

- Ein Paar aus Netz und Körper ist nur noch `certain`, wenn alle Flächen des Körpers eben sind und er geschlossen ist, wenn ein Punkt in beiden gefunden wurde (sie überschneiden sich dann sicher) oder wenn schon die Boxen den Abstand zeigen.
- Hat der Körper eine gekrümmte Fläche, wird der gemessene Abstand weiter gemeldet. `certain` ist `false`, `uncertain` nennt den Grund, `min_clearance_at_least` ist das, was die Boxen zeigen, sonst 0, und `min_clearance_at_most` fehlt. `inspect.removal_path` antwortet für so ein Paar `undecided` statt `free`.
- Paare zweier exakter Körper sind unverändert, der Vernetzer auch.

**Zylinder, Kegel, Kugel und Torus** gelten ebenfalls als nicht sicher. Eine geschlossene Schranke für die Sehnenhöhe der Dreiecke auf diesen Flächen habe ich in solidcore nicht gefunden. `sagitta` in `solidcore-blend` (`join_gap.rs`) rechnet nur die Höhe eines Kreisbogens über seiner Sehne, für die Nähte von Verrundungen. Es fehlt eine Funktion, die für ein Dreieck auf so einer Fläche die größte Abweichung aus Radius und Eckpunkten ausrechnet. Das wäre eine eigene Änderung in solidcore. Folge bis dahin: Eine Welle oder Bohrung neben einem Netz ist nur dann sicher frei, wenn die Boxen es zeigen.

**Antwortsatz für den Thread:**

> Fixed in the latest commit: samples on a curved face no longer count as a bound, so a mesh body beside a solid with any curved face is never certain and never counts as clear unless their boxes alone show the gap; the measured distance is still reported, and only solids with flat faces all round keep a certain result.

**Tests**

- Eben und sicher: `a_mesh_body_is_measured_on_its_triangles` (gab es schon) und `a_gap_on_triangles_right_at_the_clearance_is_not_certain` (jetzt mit ebenen Flächen).
- Frei geformt und rund, nicht sicher: `a_mesh_beside_a_curved_face_is_measured_but_not_certain`.
- Überschneidung bleibt sicher: `a_mesh_through_a_curved_face_overlaps_for_certain`.
- Ausbauweg: `a_round_part_is_not_told_clear_of_a_mesh`.
- Entfallen ist `the_range_of_a_gap_measured_on_triangles_holds_the_true_one`. Er verlangte für eine runde Bohrung genau die Sicherheit, die der Hinweis bestreitet. Er und `a_gap_on_triangles_right_at_the_clearance_is_not_certain` stammen aus der Vorarbeit zu #39282 (`c86158db5f`) und stehen nicht in main (`bbf3c1b300`). Gegen main braucht es deshalb keine Zeile `Test change:`, gegen #39282 schon. Kommt #39282 zuerst in main, dort beide Tests angleichen.

| Lauf auf `ca752fbc67` | Ergebnis |
|---|---|
| `integration`, Filter `motion_timing removal_path sweep_clearance` | 105 bestanden, 0 gescheitert |
| `integration`, Filter `schema skill length params` | 880 bestanden, 0 gescheitert |
| `solidcraft-engine --lib`, Filter `sweep_clearance removal_path motion_timing` | 48 bestanden, 0 gescheitert, 2 von vornherein ausgelassen (`ignored`) |
| `cargo fmt --all --check` | sauber |
| `cargo clippy -p solidcraft-engine --all-targets -- -D warnings` | sauber |
| `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions` | ohne Fehler |

Nicht gelaufen: `cargo xtask ci`, die ganze Testsuite, wasm, die Tests von `crates/mcp`. Die neuen Tests liefen nicht gegen den alten Code.

**Dabei gesehen, nicht geändert: Ein bewegter Körper wird für jede Position neu vernetzt**

`MeshSides::side` in `sweep_clearance_between.rs` behält die Dreiecke eines Körpers nur, solange er an derselben Stelle steht. Beim Bewegen werden sie jedes Mal neu gerechnet, außer der Körper ist eine platzierte Kopie eines Teils. Der neue Test zum Ausbauweg brauchte mit 5 mm Weg 58,8 s, allein auf einem Kern. Vier Stichproben im Lauf lagen alle im Vernetzer unter `MeshSides::side`. Mit 0,5 mm Weg sind es 8,7 s, so ist er jetzt im Commit. Die Suche darf 60 s dauern, ein längerer Weg neben einem Netz kann also an der Zeit scheitern und `undecided` ergeben. Diese Stelle ist in `5f2669ddd8` gleich, gemessen habe ich sie dort nicht. Abhilfe wäre, die Dreiecke einmal zu rechnen und mitzubewegen, wie es für Kopien schon geschieht. Das gehört nicht in diesen Commit.

**Fehler außerhalb des PR:** Ein voller Dateipuffer im Container lässt `inspect.clearance` und die Tests dazu mit „not enough available memory“ abbrechen. Issue-Text: `pr-text/issue-container-memory-file-cache.md`.

# Erste Runde

Commit: `4b66a5e45ac53c3a31403c89f8612cc26544521e` (auf dem PR als `5f2669ddd8`), direkt auf `6a318dac79124a4777e64cdfa62e8e2b8e94d24d`, ohne main.
Er liegt nur auf dem Sitzungszweig `claude/hopeful-feynman-ijgr2x` (hineingemergt). Geändert sind nur die Crate `solidcraft-engine` und `check-loop.md`.
Autor ist `Claude <noreply@anthropic.com>`, die übrigen Commits des PR-Zweigs tragen die noreply-Adresse von maxwxyz. Wenn das einheitlich sein soll, beim Übernehmen ändern.

Die Texte der Hinweise kenne ich nur aus der Zusammenfassung des PR-Managers. Die Kommentare selbst und die PR-Beschreibung kann diese Sitzung nicht lesen.

## Je Hinweis

| Hinweis | Ergebnis | Satz dazu |
|---|---|---|
| 5094704242 | trifft nicht zu | `xtask/src/assets.rs` (`needs_attribution`) nimmt `assets/locales/pending/` ausdrücklich aus, `cargo xtask assets` und `lists` sind ohne die Zeilen grün, und die meisten Dateien in dem Ordner haben keine. |
| 5094704246 | behoben | Der Probeschritt nimmt jetzt auch die Enden des erlaubten Weges, ein Schieber mit Weg 0 bis 0,5 und nur `park_at` 0 wird angenommen. |
| 5094704249 | behoben | Die Zeitgrenze gilt jetzt beim Suchen der bewegten Teile (Gelenk und Studie), beim Anfahren der Startlage und bei den Gelenkwerten der gemeldeten Lage; mehr als 100 Werte werden vor dem ersten Lösen abgelehnt. |
| 5094704252 | behoben | Verglichen werden alle Paare aus Gelenk und Index je Antrieb, auch die der Studien, eine Überschneidung wird mit dem Namen des Gelenks abgelehnt. |
| 5094704257 | behoben | In `basis` gehen jetzt die aufgelösten Studien ein, bei Formeln auch die Parameterwerte, dazu worauf die Namen im Aufruf zeigen; ist wegen der Zeitgrenze nicht bekannt, was sich bewegt, gibt es keine `basis`. |
| 5094704264 | behoben | Gesucht wird auch an den Stützstellen der Studie und in der Mitte von Abschnitten mit Formel; eine Studie, die wirklich nichts bewegt, wird weiter abgelehnt. |
| 5094704271 | behoben | Eine Lage hinter der Gelenkgrenze oder neben dem Gelenk ergibt `rejected`, eine nicht prüfbare `undecided`; bei `park_after: 0` bleibt das Teil, wo der Entwurf es hat, dort wird nichts geprüft. |
| 5094704274 | behoben | Die Schranke wird über alle Sätze und Zeitabschnitte getrennt vom kleinsten Messwert geführt und ist 0, sobald einer keine liefert. |
| 5094704278 | behoben | `pose` hat jetzt ein eigenes `at` in Sekunden; bei einem Gelenk im Weg ist das `clear_to` (im Beispiel 1,5 s), und das Schema sagt es. |
| 5094704283 | behoben | Ein Paar ohne Messwert zählt als 0, ebenso weggelassene Paare ohne bekannte Box; das gilt auch für `inspect.removal_path` und `inspect.find_removal_path`. |
| 5094704286 | in Runde 1 nur zum Teil, siehe oben | Eine Fläche, die der Vernetzer nicht in die Toleranz bringt, gilt nicht mehr mit dem gemessenen Wert als begrenzt. Der Körper wird dann gegen Netze nicht gemessen, steht in `unchecked` und zählt nie als sicher. |
| 5094704289 | behoben | Die drei Tests nutzen `f64::MIN_POSITIVE`; das ergibt null Nanosekunden und hängt nicht von der Uhr ab. |
| 5094704298 | behoben | `check-loop.md` sagt jetzt, dass eine Berührung bei `clearance` 0 zulässig ist, wenn `certain` wahr und `too_close` leer ist, und für welche Paare man nachfragen muss. |

Zu 5094704286 offen: Auch für Flächen, die der Vernetzer als in der Toleranz meldet, prüft er das an denselben vier Stellen je Dreieck. Für gekrümmte Flächen ist die Schranke damit seine Zusage und kein Beweis. Das ist seit der zweiten Runde berücksichtigt, siehe oben.

## Dazu gefunden und behoben

- Endet eine Route an einer Gelenkgrenze zwischen zwei Stützzeiten, wurden Teile, die nur der Löser bewegt, dort an ihrer Lage der vorigen Stützzeit gemessen. Das ergab einen Zusammenstoß, den es nicht gibt. Der Halt ist jetzt selbst eine Stützzeit.
- Ein Zeitplan, in dem nur der Löser etwas bewegt und nichts in der Nähe ist, kam als `free` heraus. Er ist jetzt `sampled`.
- Clippy (1.99.1) meldete in `sweep_clearance_pose_tests.rs` einen Fehler (`unnecessary_operation`), der schon am PR-Kopf stand. Die Zeile stammt aus `c86158db5f` und steht genauso in `codex/sweep-clearance-gap` (#39282), dort muss sie auch geändert werden.

## Tests

Zuerst liefen die neuen und erweiterten Tests gegen den alten Code:

- In `motion_timing_tests.rs` scheiterten neun: `a_guard_is_parked_where_its_joint_lets_it`, `a_loop_that_locks_is_told`, `a_reply_ends_with_a_parameter_it_depends_on`, `a_stop_between_two_samples_has_everything_where_it_is_then`, `a_study_plays_on_the_same_clock`, `a_study_that_moves_for_a_short_while_moves_something`, `no_joint_is_solved_once_the_time_is_out`, `parts_are_parked_where_their_joints_let_them`, `two_movers_do_not_drive_the_same_joint`.
- In `sweep_clearance_pose_tests.rs` scheiterte `triangles_stand_off_the_faces_by_what_the_mesher_reports`.
- `the_least_room_counts_a_pair_that_could_not_be_measured` (4274, 4283) lief am alten Code mit einer Ausgabe statt der Prüfung: In allen vier Aufrufen kam eine Schranke von rund 10 mm heraus, erwartet ist 0.

Ein gescheiterter Test hält beim ersten Fehler an. `no_joint_is_solved_once_the_time_is_out` scheiterte am alten Code schon an der `basis`, die Zählung der Lösungen und die Grenze von 100 Werten kamen dort nicht mehr dran. Ebenso der Teil mit der Formel im Studientest. Für 5094704242 und 5094704298 gibt es keinen neuen Test, 5094704289 ändert nur Tests.

Auf dem Endstand:

| Lauf | Ergebnis |
|---|---|
| `integration`, Filter `motion_timing removal_path sweep_clearance` | 103 bestanden, 0 gescheitert |
| `integration`, Filter `schema skill length params` | 880 bestanden, 0 gescheitert |
| `solidcraft-engine --lib`, Filter `sweep_clearance removal_path motion_timing` | 48 bestanden, 0 gescheitert, 2 von vornherein ausgelassen (`ignored`) |
| `cargo fmt --check` | sauber |
| `cargo clippy -p solidcraft-engine --all-targets -- -D warnings` | sauber |
| `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `assets` | ohne Fehler; `app-geometry` nennt veraltete Zeilen in seiner Liste, keine davon aus dieser Änderung |

Die beiden `integration`-Läufe waren vor der letzten Änderung, die nur die eine Testzeile für Clippy im Bibliotheksteil betrifft.

## Nicht gelaufen

- `cargo xtask ci` und die ganze Testsuite.
- Clippy und Tests der anderen Crates im PR (`ui-egui`, `cad-geom` in `solidcore/`). Dieser Commit ändert dort nichts.
- Der wasm-Build und die Tests von `crates/mcp`, das `check-loop.md` ausliefert.
- Ein echter Körper mit einer Fläche außerhalb der Toleranz: 5094704286 ist an gebauten Berichten des Vernetzers geprüft, nicht an einem solchen Modell.

## Sätze der PR-Beschreibung, die zu prüfen sind

Ich kann die Beschreibung nicht lesen. Falls sie eines davon sagt, stimmt es nicht mehr:

- `rejected` gebe es nur für eine Parklage außerhalb des Gelenkwegs. Es gilt jetzt auch für abgestellte Teile, die ein Gelenk dort nicht zulässt, und zwei Antriebe desselben Gelenkwerts werden abgelehnt.
- `pose` gebe die Lage bei `at`. Bei einem Gelenk im Weg ist es `clear_to`, und `pose.at` nennt die Zeit.
- `at_least` gelte für die gemessenen Paare oder die ganze Zeit. Es gilt für alle geprüften Paare in den Abschnitten ohne Zusammenstoß und ist 0, wenn ein Paar nicht gemessen wurde.
- `basis` hänge nur an Aufruf, Körpern, Lagen und Gelenken. Die Parameter der Studien gehören jetzt dazu, und bei abgelaufener Zeit ist sie `null`.
- Eine Zahl zu den Tests: `motion_timing_tests.rs` hat sechs Tests mehr, `sweep_clearance_pose_tests.rs` einen.

Eine Zeile `Test change:` braucht nur, wer gegen #39282 vergleicht: `triangles_stand_off_the_faces_by_what_the_mesher_reports` erwartet für eine Fläche 0,04 mm außerhalb jetzt „nicht bekannt" statt 0,04 mm.

## Nachtrag: die langsame Suche

**Commit:** `7c00cbbeb0db0cc7626e04ce3ca09d7c90590a21`, direkt auf `ca752fbc6797a25237e9a3d245b0d77f3867ac3c`. Nur auf dem Sitzungszweig. `ca752fbc67` bleibt unverändert und kann auch allein bereitstehen.

**Ursache:** Ein Körper, der sich bewegt, wurde für jede gemessene Position neu vernetzt. Wiederverwendet wurde nur das Netz von platzierten Kopien eines Teils. Das war schon vor `ca752fbc67` so (`5f2669ddd8`).

**Änderung:** Das Netz entsteht einmal, wo der Körper zuerst gemessen wird, und geht dann mit ihm mit, solange seine Form dieselbe bleibt. Es zählt zum selben Speicherbudget wie die übrigen Netze und wird bei Platzmangel als letztes freigegeben. Eine Datei, `sweep_clearance_between.rs`, dazu ein Zähler für den Test.

**Gemessen**, im selben Programm mit altem und neuem Weg nacheinander, ohne andere Last. Ein Rundstab mit Radius 4 mm und 10 mm Länge bewegt sich neben einem Netzkörper, 0,24 mm entfernt:

| Aufruf | Messungen | vorher | nachher |
|---|---|---|---|
| `inspect.removal_path`, 0,5 mm | 66 | 6,9 s | 2,0 s |
| `inspect.removal_path`, 5 mm | 514 | 58,3 s | 13,2 s |
| `inspect.sweep_clearance` mit `gap_tolerance`, 5 mm | 82 | 1,8 s | 0,5 s |

**Gleiches Ergebnis:** Gleiche Antworten mit gleich vielen Messungen, nur die Abstände weichen in den letzten Stellen ab: bei `removal_path` um 6e-17 mm, bei `sweep_clearance` um 6e-12 mm. Das kommt vom Rechnen mit verschobenen statt neu erzeugten Eckpunkten.

**Was noch Zeit kostet:** etwa 25 ms je Messung. In einer Handvoll Stichproben mit dem Debugger steckte sie vor allem in den zusammenhängenden Teilen des Netzes, die für jede Position neu bestimmt werden. Auch die ließen sich mitnehmen. Das ist hier nicht gemacht, es wäre mehr als die kleine Änderung.

| Lauf auf diesem Commit | Ergebnis |
|---|---|
| `solidcraft-engine --lib`, Filter `sweep_clearance removal_path motion_timing` | 49 bestanden, 0 gescheitert, 2 von vornherein ausgelassen (`ignored`) |
| `integration`, derselbe Filter | 105 bestanden, 0 gescheitert |
| `cargo fmt -p solidcraft-engine -- --check` | sauber |
| `cargo clippy -p solidcraft-engine --all-targets -- -D warnings` | sauber |
| `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions` | ohne Fehler; `app-geometry` nennt veraltete Zeilen in seiner Liste, keine davon aus dieser Änderung |

Neuer Test: `a_solid_that_moves_past_a_mesh_is_meshed_once`. Ein Rundstab senkt sich auf einen Netzboden, ein Block dreht sich um 90 Grad daneben. Er prüft, dass je Aufruf einmal vernetzt wird und dass der kleinste Abstand stimmt (2 mm und 5 mm). Am alten Weg ist er nicht gelaufen. Kein vorhandener Test ist geändert.

Vorschlag für den Satz im PR, falls der Commit dazukommt: "A solid that moves past a mesh body is now meshed once instead of at every position. In the example of the thread, a 5 mm way takes 13 s instead of 58 s, with the same answer."
