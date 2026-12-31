# Text-IDs in Auswahllisten: 44051, 44338, 44292, 44442

Je ein Commit direkt auf dem PR-Kopf, `main` nicht gemergt, nichts auf die PR-Zweige gepusht.

## 44051

- PR-Kopf `564336d062d69a6aabe7670e958dda226b97c98f`
- Commit 1, Text-IDs: `f410610b00dee5a79434e1be09381b3b328ca584`
- Commit 2, französischer Name „Répétition de composants“ für `cmd.solid_pattern_follow`: `3a2535c7fd86990aae982b67d3baa51c03dadee9`. Das ist die Spitze. Wortlaut wie „Répétition circulaire“ und „Répéter les composants“ im Katalog.
- IDs: `ui.pattern_type_rectangular`, `ui.pattern_type_circular` (neu), `ui.path` (vorhanden).
- Die Bedienelemente heißen nach der Liste: `dialog:Type:Rectangular` ist jetzt `dialog:Type:ui.pattern_type_rectangular`, ebenso Circular und Path. Vier Teststellen und zwei Szenarien sind angepasst.
- Lief auf `3a2535c7fd`: ui_kit_guard_tests, alle Tests mit „pattern“ oder „i18n“, darunter der Test für den französischen Namen: 375 bestanden, 0 fehlgeschlagen. Szenarien `tool_mode_keeps_*`: 7 bestanden. `lists`, `fmt --check` und `i18n --check` sauber.
- Clippy `--all-targets -D warnings` auf `3a2535c7fd` für solidcraft-doc, solidcraft-engine und solidcraft-ui-egui: sauber.

## 44338

- PR-Kopf `be2426230a87331bc8ae1a005b41afca6a48774b`
- Commit 1, Text-IDs: `83e703a2cfe4dd73704d4fbd5de093f81da60565`, dieselbe Änderung wie in 44051; die Übersetzungsdatei ist gleich ergänzt.
- Commit 2, französischer Name: `325144e7c8a34d0842a62db43c87c4b491a8263a`. Der Eintrag fehlte dort auch. Das ist die Spitze.
- Lief auf der Spitze: ui_kit_guard_tests, „pattern“ und „i18n“: 346 bestanden, 0 fehlgeschlagen. Szenarien `tool_mode_keeps_*`: 7 bestanden. `lists`, `fmt --check` und `i18n --check` sauber.
- Clippy `--all-targets -D warnings` auf `325144e7c8` für solidcraft-doc, solidcraft-engine und solidcraft-ui-egui: sauber.

## 44292

- PR-Kopf `5bf913ac57f26f4fa4c3ff878c8db26b76883de0`
- Commit: `a0e453b4219baadd838a3e6765cfba85a6927c2b`
- IDs: `ui.hole_far_none` (neu, mit den heutigen Übersetzungen von „None“, weil keine vorhandene ID in allen Sprachen denselben Text hat), `ui.counterbore` und `ui.countersink` (vorhanden).
- Die Liste wird nur über die Position gelesen, kein Test und kein Szenario nannte die alten Wörter.
- Lief: ui_kit_guard_tests, „hole“ und „i18n“: 602 bestanden, 0 fehlgeschlagen, 2 im Bestand als ignoriert markiert. `lists` und `fmt --check` sauber.
- Clippy `--all-targets -D warnings` auf `a0e453b421` für solidcraft-doc, solidcraft-engine, solidcraft-ui-kit, solidcraft-ui-intent, ui-kit-gallery, solidcraft-ui-egui und cad-geom (in `solidcore/`): sauber.
- `i18n --check` auf `a0e453b421`: sauber.

## 44442

- PR-Kopf `ec04166b575fed07ce131143f8bc9129617c03f6`
- Commit: `adb9e30d77e421d307418efdef8f8301fb699135`
- ID: `ui.radius` (vorhanden, in allen Sprachen derselbe Text wie „Radius“ heute).
- Die Auswahl wird nur über die Position gelesen, kein Test und kein Szenario nannte das alte Wort.
- Lief: ui_kit_guard_tests, Rib- und Web-Tests und „i18n“: 396 bestanden, 0 fehlgeschlagen. `lists` und `fmt --check` sauber.
- Clippy `--all-targets -D warnings` auf `adb9e30d77` für solidcraft-doc, solidcraft-engine, solidcraft-io, solidcraft-kernel, solidcraft-ui-egui und cad-geom (in `solidcore/`): sauber.
- `i18n --check` auf `adb9e30d77`: sauber.

## Für alle vier

- Verglichen über alle 43 Sprachen: Keine Beschriftung ändert sich.
- Gespeichert wird die Position, nicht das Wort. Der Text steht nur in den Namen der Bedienelemente (`dialog:<Feld>:<Auswahl>`), nach denen Tests, Szenarien und der Steuerkanal klicken.
- Clippy: je PR die Pakete, die der ganze PR ändert, mit `--all-targets` und `-D warnings`. Ergebnis steht beim PR.
