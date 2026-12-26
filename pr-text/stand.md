# Stand der Korrekturen

Alle Commits liegen in der Geschichte dieses Zweigs und sind über ihre SHA erreichbar.

## Toleranzkette, auf `ef01e20165292ce665f07cb00c8a51a85fae723b`

| PR | Commit | Inhalt |
|---|---|---|
| #40295 | `6f1e76306984f01799a47f84c5ef81d1eeffbf77` | `spread_sum` prüft auch die beiden Mittelwerte |
| #40296 | `136732997fd7361f2c84453d3d1637aa6570427a` | `failure_limits` prüft den Bereich zuerst, Abbruch auch beim Auswerten |
| #40361 | `b56a25546b57cddac798aab785cd495aab820557` | Planungsbreite nahe 1e308 |

Fertig: Tests und Clippy für cad-geom und feature-tolerance sind auf `b56a25546b` bestanden. Es fehlt nichts.
Der Zweig `claude/tolerance-small-fixes` ist nicht angelegt, weil diese Sitzung nur auf ihren eigenen Zweig pushen darf.

## #41535, auf `dad6a190f437587a2afa1f224cb8e76f89de89ea`

| Commit | Inhalt |
|---|---|
| `128cf34f7b0a745ca42579536d5b8e71190235b6` | `drawing.check` beurteilt ein Schweißsymbol so, wie es auf dem Blatt steht (5062150513) |
| `c36482a1da6caa9c25f7e44e4f20ff0c28b6a2d1` | Doku zu Profilen ohne `weld_symbols` (5062150523) |

Fertig: Die gewünschten Testgruppen sind bestanden, ohne die Korrektur schlägt der neue Test fehl. Clippy ist für doc
ganz und für engine bis auf die volle Unit-Testfassung sauber, die hier nicht in den Speicher passt.
