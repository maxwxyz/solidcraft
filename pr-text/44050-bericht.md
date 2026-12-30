# PR 44050: Korrekturen nach der Review

Commit: `9d1289d972a5a60e8f864a417e59fec2f0556099`, direkt auf `2e4886465f81ed0506d6ed71c00a2a38c9045715`, auf dem eigenen Zweig `claude/smooth-across-mirror-review`. Der PR-Zweig ist unverändert.

**main ist nicht gemergt.** Max hat den Merge in der Übergabe ausgeschlossen, darüber entscheidet Max. Der Kommentar von bherbruck bittet ausdrücklich darum.

## Punkte von bherbruck

1. **Ebene Fläche als Mirror Plane (5093579193).** Patch, Boundary Surface und Match Surface nehmen die Fläche jetzt an, auch in der Prüfung vor dem Befehl. Die Ebene folgt der Fläche, wenn sich der Körper ändert oder seine Komponente verschoben wird.
   - `a_mirrored_edge_takes_the_picked_plane_it_lies_in`: wählt im Patch-Fenster eine Fläche und drückt OK.
   - `a_patch_takes_a_face_as_its_mirror_plane_and_follows_it`: die Ebene folgt der Fläche.
   - `a_mirror_plane_is_picked_where_a_moved_component_is_shown`: Boundary. `a_match_takes_its_mirror_plane_onto_a_moved_body`: Match.
2. **Edit Feature an einem Patch in einer verschobenen Komponente (5093579189).** Kante und Stetigkeitspunkt werden im System der Komponente verglichen, das Fenster öffnet.
   - `an_unchanged_edit_keeps_a_patchs_mirror_plane_where_the_part_is_moved`
3. **Ebene mit Formel (5093579198).** Sie geht mit ihrer Formel unverändert zurück. In einer verschobenen Komponente wird die Verschiebung an die Formel angehängt.
   - derselbe Test, Fall `{"origin": [0, "side", 0], …}`

## Übrige Bot-Hinweise

4. **Ausdrückliche Ebene beim Match in verschobener Komponente (5093579174).** Die Ebene wird mit den Kanten auf den Körper umgerechnet.
   - `a_match_takes_its_mirror_plane_onto_a_moved_body`
5. **Abweichung zwischen den Abtastpunkten (5093579178, 5093579184, 5093579202).** Eine gemeinsame Funktion in solidcore schließt jede Spanne über ihre Kontrollpunkte ein. Patch, Match und Boundary benutzen sie.
   - `a_narrow_bump_off_the_mirror_plane_is_seen` (solidcore-ops), `a_narrow_bump_off_the_mirror_plane_is_refused` (Patch und Match)
6. **Mitte aus dem Anzeigenetz (5093579195).** Von mehreren Ebenen zählt jetzt der größte Abstand entlang der exakten Kurve, das Netz wird nicht mehr gelesen.
   - `a_mirrored_edge_takes_the_picked_plane_it_lies_in`
7. **Ursprungsebene ohne Komponente (Hinweis ohne Nummer, `mirror_edges.rs:204`).** Sie wird als Ebene der eigenen Komponente gesendet.
   - `an_unchanged_edit_keeps_a_patchs_mirror_plane_where_the_part_is_moved`, Fall `"XZ"`

Jede Korrektur wurde einzeln abgeschaltet, der genannte Test scheiterte dann. Die Schalter dafür sind wieder entfernt.

## Geprüft

Alles auf dem Stand des Commits, in Debug-Bauten:

| Was | Ergebnis |
|---|---|
| Engine: Match, Boundary, Mirror, `surface::`, Schemas | 1421 bestanden |
| Fenster: Patch, Boundary, Mirror, Auswahl, `dialogs_surface` | 428 bestanden |
| Design: Flächen, Mirror, Patch, Platzierung | 498 bestanden, 11 ausgelassen |
| `solidcraft-kernel-solidcore`: Match, Fill, Kurvennetz | 218 bestanden, 2 ausgelassen |
| `solidcore-kernel` Kurvennetz und Mirror | 123 bestanden |
| `solidcore-ops` Kurvennetz und Mirror | 15 bestanden |
| Clippy mit `-D warnings --all-targets` für alle sechs geänderten Crates | sauber |
| `cargo xtask` `lists`, `app-geometry`, `mesh-decisions`, `layers`, `ui-containers` | bestanden |

## Nicht geprüft

- Volles `cargo xtask ci`, `cargo xtask i18n`, der Web-Bau. Keine neuen Bilder: Texte und Aussehen der Fenster sind gleich.
- Fläche wählen und OK drücken im Fenster ist nur bei Patch getestet. Bei Boundary und Match prüft der Test den Befehl.
- Konflikte mit main, weil nicht gemergt wurde.

## Grenzen

- Eine Schnittkurve ohne Kontrollpunkte wird weiter an 257 Punkten geprüft.
- Match auf einem Körper, der woanders steht als die aktive Komponente: eine gewählte Fläche oder benannte Ebene bleibt dort fest, wo sie beim Erstellen lag, und wird nicht mitgeführt.
- Eine Formelebene in einer verschobenen Komponente wird mit jedem Bearbeiten länger.

## Überholte Sätze der Beschreibung

- „If several planes are picked, each edge takes the one nearest to it.“ Neu: „… each edge takes the one it lies nearest to along its whole length.“
- „A Mirror Plane field asks for one, with the usual picking.“ Ergänzen: „a plane or a planar face, which the surface then follows“.
- Die Tabelle unter Validation und der Satz „Run on `2e4886465f…`“: durch die Werte oben ersetzen.
- „Edit Feature opens with the choice and the plane as they were set“ stimmt erst mit diesem Commit auch in verschobenen Komponenten und bei Formeln.
