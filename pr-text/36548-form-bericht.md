Commit `efee8d53f94ab303afb30535c75b65e00b218633`, zwei Commits auf `dffbf143071d1711908b0b235bc59ee60699dbfa` (44626 mit den Korrekturen aus dem Review). Der zweite Commit baut direkt auf `b4b50d3879fe736488f91c5fd28730d19e8eda14` auf, dem Stand des Entwurfs. Er gehört dazu: In `b4b50d3879` schlägt ein neuer Test wegen eines falschen Befehlsnamens fehl.

PR-Text: `pr-text/36548-form.md`, Bilder: `pr-text/36548-form/`. Teil 1 und Teil 2 der Übersicht sind damit gebaut. Offen bleiben Teil 3 (Frage an die Maintainer), Teil 4 und Teil 5.

**Reihenfolge:** Der Zweig enthält `dffbf14307`, also auch die drei Korrekturen, die bei 44626 noch auf die Bitte eines Maintainers warten. Der PR kann erst nach 44626 gemergt werden.

**Fremder Fund:** `pr-text/issue-nan-sign-test.md`. Ein Test in `solidcraft-sketch` vergleicht das Vorzeichen von NaN und schlägt in einem Bau ohne Optimierung immer fehl. Nutzer sind nicht betroffen. Mit dem Entwicklungsprofil des Projekts ist das nicht geprüft.
