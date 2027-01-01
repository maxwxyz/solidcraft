# PR 45832: zwei Bot-Hinweise

Commit: `eb986e055986a6300d7c4b2c9670cee100af0013`, direkt auf `fd0f933c42d0c487ef211a53fa4ebfcea819aadf`.

Er liegt als Git-Bundle in `pr-text/45832-hinweise.bundle` (Zweig `align-45832-hinweise`). Ein `git fetch` aus dieser Datei
in einem Klon, der `fd0f933c42` hat, holt den Commit mit genau diesem SHA. `pr-text/45832-hinweise.patch` ist derselbe
Commit als Patch. Direkt über den Sitzungszweig erreichbar ist er nicht: Dafür müsste ein neuerer `main` in dessen
Historie, und das ist für diesen Zweig ausgeschlossen.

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

## Zusammenführen mit main

`git merge-tree` mit `main` `00b39ba447` aus tangency-labs/solidcraft: kein Konflikt. In `apply` bleiben der Block
`if job.is_ok()` und die Zeilen darunter wie auf `fd0f933c42`. Die bisher gezeigten Picks werden am Anfang gemerkt und
im Zweig mit `AlignEase` zurückgestellt.

Probeweise gebaut wurde der Mischstand mit `main` `3e9874e23f` (nicht im Commit). Tests zu Align, Vorschau, Hervorhebung,
Move, Joint, Frame-Picks und Viewport: 1986 bestanden, 1 gescheitert. Gescheitert ist
`synchronous_placement_preview_requests_first_animation_repaint`, ein neuer Test aus `main` (`220c497da8`). Er verwirft in
seiner ersten Zeile die Ausgabe von `run_ui`, und das meldet `vendor/egui` nur mit eingeschalteten `debug-assertions`, also
beim Bau mit dem Profil `dev`. Das Profil `ci` schaltet sie aus. Mit dem Profil `ci` und auf reinem `main` habe ich ihn nicht
laufen lassen.

## Was lief, auf dem Commit selbst

- Tests zu Align, Vorschau, Hervorhebung, Move, Joint Origin und Viewport: 1637 bestanden, 0 gescheitert, beide neuen Tests dabei.
- Clippy `-p solidcraft-ui-egui --all-targets -D warnings`, `app-geometry`, `layers`, `lists` und rustfmt für die drei geänderten Dateien: sauber.
- Ohne die Korrektur (Quellen von fd0f933c42, neue Tests): genau die zwei neuen Tests scheitern, 40 andere in `dialogs_align` bestehen.
- UI-Szenarien: 232 bestanden, aber auf der vorigen Fassung. Nach dem Umstellen von `apply` nicht wiederholt.
- Nicht gelaufen: volles `cargo xtask ci`, Windows, macOS.
- Keine neuen Bilder: In den gezeigten Lagen liegt kein Buchstabe auf einem anderen. Die App wurde dafür nicht neu gestartet.
