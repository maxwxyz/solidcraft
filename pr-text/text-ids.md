# Text-IDs in Auswahllisten: 44051, 44338, 44292, 44442

Je ein Commit direkt auf dem PR-Kopf, `main` nicht gemergt, nichts auf die PR-Zweige gepusht.

## 44051

- PR-Kopf `564336d062d69a6aabe7670e958dda226b97c98f`
- Commit 1, Text-IDs: `f410610b00dee5a79434e1be09381b3b328ca584`
- Commit 2, französischer Name „Répétition de composants“ für `cmd.solid_pattern_follow`: `3a2535c7fd86990aae982b67d3baa51c03dadee9`. Das ist die Spitze. Wortlaut wie „Répétition circulaire“ und „Répéter les composants“ im Katalog.
- IDs: `ui.pattern_type_rectangular`, `ui.pattern_type_circular` (neu), `ui.path` (vorhanden).
- Die Bedienelemente heißen nach der Liste: `dialog:Type:Rectangular` ist jetzt `dialog:Type:ui.pattern_type_rectangular`, ebenso Circular und Path. Vier Teststellen und zwei Szenarien sind angepasst.
- Lief auf `3a2535c7fd`: ui_kit_guard_tests, alle Tests mit „pattern“ oder „i18n“, darunter der Test für den französischen Namen: 375 bestanden, 0 fehlgeschlagen. Szenarien `tool_mode_keeps_*`: 7 bestanden. `lists`, `fmt --check` und `i18n --check` sauber.
