# Stand

Diese Datei ist nur für die Übergabe zwischen den Sitzungen, sie gehört in keinen PR.

- **41532** (Shell, Dome, Bounding Solid): zwei Commits direkt auf `a7955a5ea0`, der PR-Zweig lässt sich damit vorspulen bis `e8df18b489c7db8659e42a266c23798085347cd7`. `0790f04c5893c9ef5718c932d75be4d63343b652` behebt Hinweis 5062232300 (freier Zug bei Both), `e8df18b489c7db8659e42a266c23798085347cd7` behebt Hinweis 5062232306 (Fläche wandert mit dem Parameter). Ohne die Korrektur schlagen die beiden neuen Tests fehl. Es fehlt noch: Testlauf mit der Korrektur, Clippy, die xtask-Prüfungen.
- **41666** (Undo nach dem Bearbeiten von Move/Copy, Issue 41665): ein Commit direkt auf `main` 950f1bcde1: `0aeb94354f6d1f2d14e0e38079fe8fd384d46184`. Es fehlt noch: Testlauf auf 950f1bcde1, Clippy, ein Bild nach dem Undo mit der Korrektur und der Text `pr-text/41666.md`.
