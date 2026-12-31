# PR 44070: Szenario `chamfer_follows_named_selection`, Schritt 26

Stand: 31.12.2026. Nichts auf GitHub geschrieben, nichts auf den PR-Zweig gepusht.

## Ergebnis

Der Fehler ist echt und auch für den Nutzer sichtbar. Er steckt in `main`, nicht in der Änderung des PRs. Der Merge mit
`main` hat ihn nur so weit verstärkt, dass das Szenario ihn bemerkt. Zeitverhalten ist es nicht.

Der Rollstand eines Werkzeugfensters bleibt nach dem Schließen erhalten. Das nächste Fenster öffnet sich an derselben
Stelle. Im Szenario läuft das so:

1. Im ersten Fenster wird eine Auswahl abgelehnt (Schritt 15). Danach ist der Inhalt nach unten gerollt.
2. „Edit Chamfer“ öffnet sich genauso gerollt. „Edges“, „Edges From“ und „Unlink“ liegen über dem sichtbaren Bereich.
3. `dialog:unlink_picks` meldet sich nur, wenn es zu sehen ist. Das Warten endet in der Zeitgrenze.

Vor dem Merge war das Fenster auch schon gerollt, aber nur um 75 Punkte: „Unlink“ blieb knapp sichtbar. Mit `main` kam
die Zeile „Keep edges“ bei der Fase dazu (2925b99a64, #7272). Seitdem sind es 108 Punkte, und „Unlink“ ist verdeckt.

## Läufe

Linux, Testbau ohne Optimierung von `solidcraft-ui-egui`, Fenster 1280 × 720.

| Stand | Szenario | Ergebnis |
|---|---|---|
| Kopf eb0708b2bb | 4 Läufe | 4 mal Zeitgrenze in Schritt 26 |
| PR vor dem Merge, bac8708275 | 3 Läufe | 3 mal bestanden |
| `main`-Elternteil aebc7b8a6f | 3 Läufe | 3 mal Ende in Schritt 9: die Zeile „Edges From“ gibt es dort noch nicht |
| Kopf mit Korrektur | 3 Läufe | 3 mal bestanden, je etwa 2 s |

Weil das Szenario auf `main` die Funktion des PRs braucht, lief dort zusätzlich ein kleines ohne sie: Fase bearbeiten,
Fenster rollen, Esc, wieder bearbeiten (1280 × 600). Höhe der Zeile „Edges“ beim ersten und beim zweiten Öffnen:

| Stand | erstes Öffnen | zweites Öffnen |
|---|---|---|
| `main` aebc7b8a6f | 312 | 188, verdeckt |
| Kopf eb0708b2bb | 312 | 188, verdeckt |
| Kopf mit Korrektur | 312 | 312 |

## Korrektur

`crates/ui-egui/src/dialogs.rs`: Jedes neu geöffnete Werkzeugfenster beginnt oben. Bisher galt das nur für drei Arten
von Fenstern. Solange ein Fenster offen ist, bleibt der Rollstand wie bisher. Szenario, Erwartung und Zeitgrenze sind
unverändert. Die Änderung wirkt auf alle Werkzeugfenster, nicht nur auf die des PRs.

Neuer Test: `a_window_opens_at_its_first_row_after_one_that_was_scrolled` in `dialogs_all_tests.rs`.

## Prüfungen mit der Korrektur

- `tests/scenarios.rs`: 231 bestanden, 1 ignoriert (`adhoc`, nur zum Ausprobieren).
- Tests zu linked_picks, chamfer und named selections: 95 bestanden.
- Alle Tests von `solidcraft-ui-egui --lib`: 14026 bestanden, 3 fehlgeschlagen, 61 ignoriert. Die drei brechen auf dem
  Zweig zu 44980 im mitgelieferten egui ab („Dropped TexturesDelta“), dort ohne diese Korrektur:
  `a_fallback_face_with_a_line_gap_stays_on_the_first_faces_baseline`,
  `a_leading_face_with_a_line_gap_keeps_its_text_in_the_middle_of_the_row` und
  `frame_chips_use_smaller_free_regions_and_hide_only_what_does_not_fit`. Auf eb0708b2bb ohne Korrektur liefen sie nicht.
- Clippy für `solidcraft-ui-egui`, alle Ziele, `-D warnings`: sauber.
- Nicht gelaufen: `cargo xtask ci`, Windows, macOS. Das Protokoll des CI-Laufs 164079218067 war von hier nicht lesbar.

## Commit

Der Commit sitzt direkt auf eb0708b2bb (Änderung an zwei Dateien) und liegt als `pr-text/44070-szenario.patch` bei. Auf
diesem Sitzungszweig liegt die Arbeit zu 44980. Der Commit selbst ließe sich hier nur mit Force-Push oder durch Einmischen
von `main` ablegen. Anwenden, auf dem Kopf eb0708b2bb:

```bash
git am pr-text/44070-szenario.patch
```

`git am` übernimmt den Autor. Der Committer ist, wer den Befehl ausführt.

## Kommentar (Englisch)

> The timeout in `chamfer_follows_named_selection` was a real bug, and it is already on `main`: a tool window kept the scroll position of the window before it. After the merge the chamfer window is one row taller (Keep edges, #7272), so Edit Chamfer opened with Edges From and Unlink scrolled out of sight. Every tool window now opens at its first row; the scenario is unchanged and passes, and there is a new test for it.
