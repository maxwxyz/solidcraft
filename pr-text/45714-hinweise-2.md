# 45738 (Issue 45714), Nachtrag zu 5114400630

Ein Commit direkt auf `3669091bcb1ecb38aaff30a7423564ae1d676587`, ohne main:

`1416e4fd26e3cbd27548aa0f15b9ec4527970df3` Show the same faces on a body pasted together with a component

## Ergebnis

Der Fall trifft zu, mit beiden Teilen. Der neue Test `a_body_cut_with_a_component_shows_the_same_faces_in_another_design` scheitert auf 3669091bcb:

- Die Flächen der Tasche sind grau statt blau, das Aussehen des Schritts fehlt.
- Eine Rippe, die an der Stelle der verschwundenen Rundung steht, wird rot statt grau.

Derselbe Körper ohne Komponente war schon richtig. Der Fall entsteht nur beim Ausschneiden. Beim Kopieren mit beidem in der Auswahl nimmt das Fenster nur die Komponenten.

## Korrektur

`ForeignCopy` hat das neue Feld `face_looks`. Darin stehen für die kopierten Körper die Aussehen, die ihre Flächen zeigen, immer aus `copied_face_looks`. Das Einfügen liest nur noch dieses Feld und nicht mehr `appearances.faces` des kopierten Dokuments.

## Antwort zu 5114400630 (englisch, zum Einfügen)

> Confirmed and fixed in 3669091bcb and 1416e4fd26: a body pasted into another design now always takes what its faces show, also when it was cut together with a component. Before, painted faces came along only when a feature had a finish, and in the mixed cut a carried finish whose face is gone colored another face while the finish from the features was lost (`a_body_pasted_into_another_design_keeps_every_faces_finish`, `a_body_cut_with_a_component_shows_the_same_faces_in_another_design`).

## Was lief

| Was | Ergebnis |
|---|---|
| Neuer Test auf 3669091bcb | scheitert wie oben |
| Engine, Integration: Aussehen, Bibliotheken, Einfügen aus einem anderen Design, Zwischenablage der Zeitleiste, alte Flächenauswahlen | 91 bestanden |
| Engine, Bibliothek: Tests zu Einfügen, Kopieren, Ausschneiden, Aussehen aus den 17 Dateien, die das Einfügen aus einem anderen Design berühren | 897 bestanden |
| Fenster, Bibliothek: Zwischenablage, Verlauf im Hintergrund, Aussehen, Einfügen | 344 bestanden |
| Clippy `--all-targets` für die Engine, in zwei Hälften der Tests | ohne Befund |
| `cargo fmt --all --check`, `cargo xtask` lists, layers, app-geometry, mesh-decisions | bestanden |

Nicht gelaufen: alle übrigen Tests, Clippy für das Fenster (dort ist nichts geändert) und `cargo xtask ci`.

Zahl für „Validation“, falls gewünscht: `engine: after the last review fix, the tests of pasting, copying and appearances, 988 passed`.

## Fund, nicht behoben

Werden ein Körper und eine Komponente zusammen ausgeschnitten und in ein anderes Design eingefügt, kommt nur der Körper an. Die Komponente fehlt, ohne Meldung. Nachgestellt im Fenster mit einem vorübergehenden Test: 1 Körper und 0 Komponenten statt 2 Körper und 1 Komponente.

Die Stelle steht so schon auf main: `component_foreign.rs`, `if copy.bodies.is_empty()`. Komponenten werden nur eingefügt, wenn kein Körper dabei ist. Das hat mit 45714 nichts zu tun und wäre ein eigenes Issue. Ob es dafür schon eines gibt, habe ich nicht geprüft.
