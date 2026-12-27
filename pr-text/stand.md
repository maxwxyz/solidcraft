# Stand der vier Merges von main (7032f8a737)

Sitzung: `claude/trusting-keller-y506ht`. Alle vier Köpfe stimmten am 2026-12-26, 22:29 UTC, mit dem Auftrag überein.

| PR | Kopf | Stand |
|---|---|---|
| 40162 | 9c88ca5effb3f98f354c2be014ccb842ca56c4c0 | Fertig. Merge grün, ein Fehler im PR gefunden und behoben. Für den PR-Zweig: c4d7040079e284a41289691bb5ea2992e5d4151b |
| 36393 | 289fa1f054210eeaf8077925c8902736f305b974 | Fertig, grün, auch mit Software-GPU. Keine Korrektur nötig |
| 40166 | 7c449df08d83fba926a43f196ceca22d60328b1e | Fertig, grün, auch mit Vulkan und OpenGL in Software. Keine Korrektur nötig |
| 36402 | 9270444c282781fffec9d901faaff05bc53f838a | Fertig, grün, keine Korrektur nötig |

## 40162

Mit „Follow part“ dreht sich das Dreibein beim Zug am Ring mit. Der Ring maß seinen Winkel in diesen mitgedrehten
Achsen, deshalb ging ein Teil der Drehung im nächsten Bild wieder verloren. Die Korrektur misst in den Achsen vom Drücken.
Commits: 69ebebd41ed22192c8cf1a725a43316c6aa13038 (nur Tests), c4d7040079e284a41289691bb5ea2992e5d4151b (Korrektur).

Läufe auf dem Merge 9c88ca5eff: engine 144 bestanden, 0 Fehler. ui-egui 654 bestanden, 0 Fehler, 1 ignoriert.
Clippy `--all-targets -D warnings` für engine und ui-egui sauber.

Test ohne Korrektur (69ebebd41e): der Ring drehte bei 23 Grad Zug nur um 11,5 Grad, der neue Test schlug fehl. Der Test
für die Schritte entlang eines gedrehten Pfeils bestand schon ohne Korrektur.

Mit Korrektur (c4d7040079): ui-egui 675 bestanden, 0 Fehler, 1 ignoriert (mit weiteren Filtern für Dreibeine).
Clippy für ui-egui sauber.

## 36393

Läufe auf 289fa1f054, je bestanden / Fehler / ignoriert: doc 259/0/0, engine 344/0/0, io 261/0/4, viewport 25/0/0,
viewport-gpu 154/0/4, ui-egui 1438/0/8. Clippy `--all-targets -D warnings` für alle sechs Crates sauber.

Einschränkung: In diesem Lauf gab es keinen GPU-Adapter. Tests, die einen brauchen, haben sich selbst übersprungen und
zählen trotzdem als bestanden. Lavapipe ist jetzt installiert, der Lauf mit den Variablen der CI folgt am Ende,
zusammen mit dem Szenario s20.

## 40166

Läufe auf 7c449df08d mit Software-Vulkan und den Variablen der CI, je bestanden / Fehler / ignoriert: cli 6/0/0,
doc 259/0/0, engine 342/0/0, io 261/0/4, mcp 12/0/0, ui-egui 1814/0/10, viewport 23/0/0, viewport-gpu 147/2/4.
Clippy `--all-targets -D warnings` für alle acht Crates sauber.

Rot: `opengl_a_black_multisampled_resolve_falls_back_to_1x` und `opengl_startup_msaa_check_decides_from_what_it_draws`,
beide mit "no OpenGL adapter qualifies under software". Mesa-OpenGL ist jetzt installiert, viewport-gpu läuft am Ende
für 40166 und 36393 noch einmal.

## 36402

Läufe auf 9270444c28 mit Software-GPU und den Variablen der CI, je bestanden / Fehler / ignoriert: doc 226/0/1,
engine 968/0/0, ui-egui 1622/0/11. Clippy `--all-targets -D warnings` für alle drei Crates sauber.

## Nachlauf mit Grafik

Software-Vulkan und Software-OpenGL, mit den Variablen der CI (ein fehlender Adapter ist dann ein Fehler), je
bestanden / Fehler / ignoriert:

- 36393: viewport-gpu 154/0/4, ui-egui (Section, Schnittflächen, Picken, Viewport) 1020/0/7, Szenario s20 1/0/0.
- 40166: viewport-gpu 150/0/4. Die zwei OpenGL-Tests, die vorher rot waren, bestehen.

Nicht gelaufen, bei allen vier: volle Testreihen, wasm-Bau, `cargo xtask ci`.
