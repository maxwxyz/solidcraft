# PR 45832: zwei Bot-Hinweise

Patch: `pr-text/45832-hinweise.patch`, ein Commit auf `fd0f933c42d0c487ef211a53fa4ebfcea819aadf`.
SHA in der Sitzung: `65392c994c5bbc49ac788b305919e813fa852fe6` (nicht gepusht, mit `git am` entsteht ein anderer SHA).

## Antworten für die Threads

1. `dialogs_align/frames.rs`, `overlay`:
   > Confirmed and fixed: each letter now moves out until it covers none of the letters already placed, with a fixed limit on the steps, and `three_arrows_that_end_together_keep_their_letters_apart` covers three arrows ending at one point.
2. `preview.rs`, `apply`:
   > Confirmed and fixed: the picks of an eased result now count as shown from its first step on, so the arrows never take the move of the part shown before, and `the_arrows_of_a_new_from_part_never_take_the_move_of_the_part_before` checks every frame of such a change.

## Am Code bestätigt

1. Der dritte Buchstabe zählte nur Treffer am ersten Platz und landete genau auf dem zweiten (gleiche Bildschirmposition im Test).
   Der Abstand der Plätze ist jetzt 26 statt 20 Punkte. So kann ein Buchstabe höchstens zwei Plätze versperren, und
   zwei Schritte je vorhandenem Buchstaben reichen immer.
2. Betroffen war das eine Bild, in dem das neue Ergebnis ankommt. Nicht nur Frames ohne Körper: Auch ein neu gewählter
   From-Körper bekam kurz die Bewegung des alten.

## Was lief

- Ohne die Korrektur (Quellen von fd0f933c42, neue Tests): genau die zwei neuen Tests scheitern, 40 andere in `dialogs_align` bestehen.
- Mit der Korrektur: Tests zu Align, Vorschau, Hervorhebung, Move, Joint Origin und Viewport: 1637 bestanden, 0 gescheitert.
- UI-Szenarien: 232 bestanden. Danach wurde nur noch eine Zeile in einem neuen Test für Clippy umgeschrieben.
- Clippy `-p solidcraft-ui-egui --all-targets -D warnings`, `app-geometry`, `layers`, `lists` und rustfmt für die drei geänderten Dateien: sauber.
- Nicht gelaufen: volles `cargo xtask ci`, Windows, macOS.
- Keine neuen Bilder: In den gezeigten Lagen liegt kein Buchstabe auf einem anderen. Die App wurde dafür nicht neu gestartet.
