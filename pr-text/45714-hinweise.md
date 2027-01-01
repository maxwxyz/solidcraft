# 45714, Hinweise zur Übernahme

Code: `2029613e4a857ec411c32b731fe47655f60a4ed3`, direkt auf `db2b36cc92`:

1. `cb8da56aa3` Zusammenführung mit 37875 (enthält 37711)
2. `fb79cc8aff` zwei Stellen, an denen 37875 und main ohne Textkonflikt zusammenstoßen
3. `714a784e86` Dokument
4. `f9cc39480d` Befehle
5. `2029613e4a` Fenster

## Wichtig für 37875

Punkt 2 trifft auch 37875 selbst, sobald dort main eingeführt wird. Ohne diese Korrektur fallen zwei Tests durch:

- `combine_transfers_only_the_tool_faces_in_the_same_undo_step`: main überträgt seit `c48437690e` beim Verbinden immer die von Hand gefärbten Werkzeugflächen, auch mit `transfer_appearance: false`.
- `a_ball_notched_beside_its_poles_keeps_its_names_and_colours`: der Test aus main erwartet, dass ein Schnitt die Farbe des Werkzeugs zurücklässt, 37875 nimmt sie mit.

## Andere offene PRs (geprüft mit `git merge-tree`, nichts geändert)

- 44932 (`96c61407e2`): ein Konflikt in `inspect.rs`, den es auch ohne meine Arbeit schon gibt.
- 43341 (`c4e4ddb44f`): Konflikte in `appearance.rs` und `inspect.rs`, ebenfalls schon ohne meine Arbeit.
- 45759 (`b053256225`): drei neue Konflikte.
  - `component_color.rs`: Die Seite von 45759 nehmen. Ich habe dort nur `identification_faces` auf die gemeinsame Zuordnung in `feature_faces.rs` umgestellt, 45759 schreibt die Funktion neu. Danach müssen die Zuordnung der Oberfläche und die der Kennfarbe noch einmal verglichen werden, weil es dann wieder zwei sind.
  - `viewport.rs`: Beide Seiten behalten: `marks` ersetzt `features`, `feature_looks` bleibt.
  - `viewport_appearance_tests.rs`: Beide Tests behalten.

## Kein eigenes Issue

`timeline.edit` über den Steuerkanal brach in meinem Bau mit einem Stapelüberlauf ab. Das liegt an dessen abgeschalteter Optimierung. In der veröffentlichten 0.78.0 läuft derselbe Aufruf.

Zu Kennfarben wurde nichts angefangen.
