# Stand

Diese Datei ist nur für die Übergabe zwischen den Sitzungen, sie gehört in keinen PR.

- **41532** (Shell, Dome, Bounding Solid): zwei Commits direkt auf `a7955a5ea0`, der PR-Zweig lässt sich damit vorspulen bis `e8df18b489c7db8659e42a266c23798085347cd7`. `0790f04c5893c9ef5718c932d75be4d63343b652` behebt Hinweis 5062232300 (freier Zug bei Both), `e8df18b489c7db8659e42a266c23798085347cd7` behebt Hinweis 5062232306 (Fläche wandert mit dem Parameter). Ohne die Korrektur schlagen die beiden neuen Tests fehl. Mit der Korrektur: 2.437 Tests der Fenster-Crate ausgewählt, 2.435 bestanden, 0 fehlgeschlagen, 2 ignoriert. Clippy für ui-egui, Format und die xtask-Prüfungen `app-geometry`, `layers`, `lists`, `mesh-decisions`, `ui-containers` ohne Befund. Fertig zum Übernehmen.
- **41666** (Undo nach dem Bearbeiten von Move/Copy, Issue 41665): ein eigener Commit auf diesem Sitzungszweig: `538ffb659df3d0ff2e6ca1620fda6a4903f1d0e9`. Er lässt sich ohne Konflikt auf `main` 950f1bcde1 übernehmen. Es fehlt noch: Testlauf auf 950f1bcde1, Clippy, ein Bild nach dem Undo mit der Korrektur und der Text `pr-text/41666.md`.
