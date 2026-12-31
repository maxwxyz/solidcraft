# Text-IDs in Auswahllisten: 44051, 44338, 44292, 44442

Je ein Commit direkt auf dem PR-Kopf, `main` nicht gemergt, nichts auf die PR-Zweige gepusht.

## 44051 (fertig)

- Kopf `564336d062d69a6aabe7670e958dda226b97c98f`, Commit `f410610b00dee5a79434e1be09381b3b328ca584`
- IDs: `ui.pattern_type_rectangular`, `ui.pattern_type_circular` (neu), `ui.path` (vorhanden).
- Die Bedienelemente heißen nach der Liste: `dialog:Type:Rectangular` ist jetzt `dialog:Type:ui.pattern_type_rectangular`, ebenso Circular und Path. Vier Tests und zwei Szenarien sind angepasst.
- Lief: ui_kit_guard_tests, alle Tests mit „pattern“, i18n, das ganze dialogs_all_tests-Filter: 374 bestanden, 1 fehlgeschlagen. `lists` und `fmt --check` sauber.
- Der Fehlschlag kommt nicht aus diesem Commit, siehe unten.

## Offener Fehler in 44051 und 44338

`i18n::tests::feature_name_keys_exist_in_english_and_french_without_placeholders`: „missing French key cmd.solid_pattern_follow for ComponentPattern“. In `assets/locales/pending/component-pattern-follows-holes.json` fehlt der Eintrag schon am PR-Kopf. Nicht geändert, weil nur die Listen beauftragt waren. Es fehlt eine Zeile unter `"fr"`: `"cmd.solid_pattern_follow": "Répétition de composants"`.
