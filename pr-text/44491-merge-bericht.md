# 44491: Merge von main und zwei weitere Fäden

## Abweichung vom Auftrag: der genannte main-Stand war nicht main

`cd97ae22de5a5e515afe76db79c549c76c869adb` ist die Spitze des Sitzungszweigs `claude/adoring-cannon-2vifsi` („Results after merging main, for 41537 and the cut face issue"). Ein Merge davon hätte fremde Arbeit zu 41537 in den PR gebracht. Er ergibt auch nur einen Konflikt, in `dialogs.rs`, und keinen der sechs genannten.

Gemergt ist stattdessen `7b3fec51601caf3d957e150186ee2f4df70f72cc` („Merge #43346"), der neueste main-Stand, der im Fork sichtbar ist (über `claude/auftrag-hinweise-1646`). Er ergibt genau die sechs Konflikte aus dem Kommentar. Das Original-Repository habe ich nicht gelesen. Ob main seitdem weitergelaufen ist, bitte vor dem Push prüfen.

## Commits

- Merge: `e5cd9dbc4dacd3acaf863562581e7e61499b45b3`, Eltern `37015e4fe33512c0e3de1ef38e4d2072451a3f51` und `7b3fec51601caf3d957e150186ee2f4df70f72cc`
- Zwei Fäden: `678cce36ca28a0a8f03e55be4d7041aa4603845b`, direkt darauf. **Das ist der neue Kopf für den PR.**

Beide sind nur über `claude/keen-rubin-171tw3` erreichbar. Von dort bitte nur diesen Commit pushen, nicht den Sitzungszweig. Der Commit `5d07542aa2e34cb43962ac8a128cfe8fe363114d` zu den vier Bot-Hinweisen ist nicht enthalten und bleibt über den Sitzungszweig erreichbar. Er hat ein eigenes Issue (#44949) und einen eigenen PR (#44950).

## Konfliktdateien

- `crates/engine/src/cmd/open_saved_model.rs`: `runs_on.run(rebuild)` von main, gestartet mit `kernel_thread("open-rebuild")`.
- `crates/engine/src/cmd/surface_analysis.rs`: `held_kernel::carrying(…)` an beiden Stellen von main, gestartet mit `kernel_thread("thickness")`.
- `crates/engine/src/weld_beads.rs`: `weld-beads` ganz von main; `weld-reach` mit `held_kernel::carrying(…)` von main, gestartet mit `kernel_thread("weld-reach")`.
- `crates/ui-egui/src/deferred.rs`: der neue Rumpf von `history` mit `since` und der Schleife über `after` von main; statt der nur für Windows gesetzten Stapelgröße startet `kernel_thread("history")`.
- `crates/ui-egui/src/preview.rs`: `work.progress` und `&work` von main, gestartet mit `kernel_thread("preview")`.
- `crates/ui-egui/src/apply_off_thread_tests.rs`: beide Seiten bleiben, der neue Test des PRs steht vor den neuen Tests von main.

In den ersten fünf Dateien unterscheidet sich der Merge von main nur in den Zeilen, die einen Faden starten, samt Kommentar dazu.

## Neue Fäden auf main seit dem Abzweig

Neu auf main sind außer Testcode, Dateiarbeit und Zeitwächtern: `plan-mesh`, `feature-check` und `solidcraft-interference` (nutzen `kernel_thread` schon) und `kept measurements` (nutzt ihn nicht).

Zwei Stellen mit Standardstapel sind nicht geändert, weil der Kommentar nur die beiden anderen verlangt:

- `kept measurements` (`crates/ui-egui/src/kept_measurements.rs`), neu auf main: führt `measurement.list` auf einer Kopie der Sitzung aus. Das ist dieselbe Art Arbeit wie `quick measure`, das der PR umstellt.
- `import-cache` (`crates/io/src/design/import_cache.rs`), schon vorher da: führt nach einem Import die Prüfung der Teile zu Ende, die ein Teil auch heilen kann, und misst die Körper.

Ob einer davon mehr als 2 MiB braucht, habe ich nicht gemessen.

## Was lief, auf 678cce36ca

Unter Linux:

- `solidcraft-ui-egui`: `apply_off_thread_tests` samt dem neuen Test `ok_on_an_edited_web_has_the_stack_it_needs`, `edit_in_place`, `home`, `deferred`, `preview`, Verlauf und Vorschaubilder: 1061 bestanden, 0 gescheitert, 4 ignoriert.
- `solidcraft-engine`: `open_saved_model`, `surface_analysis`, Dicke und Schweißnähte: 352 bestanden, 0 gescheitert, 4 ignoriert.
- rustfmt für alle vom PR geänderten Dateien, `cargo xtask lists`: sauber.
- `cargo xtask ui-text-ids`: kein Fehler, nur eine Warnung zu zwei Zeilen in `crates/ui-kit/src/prefs_navigation_page.rs`. Die Datei kommt von main, der PR ändert sie nicht.
- Clippy mit `-D warnings` und `--all-targets` für beide Crates: sauber.

Ein früherer Lauf neben dem Compiler scheiterte an „not enough available memory (0 MiB available)". Allein laufen dieselben Tests durch.

Nicht gelaufen: `cargo xtask ci`, die vollständigen Testläufe, die App selbst auf dem Merge, macOS und Windows. Für die zwei neuen Fäden gibt es keinen eigenen Test, der ohne die Änderung scheitert.

## Für die Antwort an bherbruck

> `main` got one more thread like these while the pull request was open: `kept measurements` runs `measurement.list` on a copy of the design with the default stack, the same kind of work as `quick measure`. It is not changed here.

> `import-cache` in `crates/io` was there before and also keeps the default stack: it finishes the check of an import's parts, which can heal one, and measures the bodies. Whether it needs more than 2 MiB has not been measured, so it is not changed either.

## Geänderte Sätze der Beschreibung

- Change, Liste der Fäden: „updating links while a part is edited in place, and the picture of a saved design" kommt dazu.
- Validation: Der erste Satz „All on `37015e4f...`" gilt nur noch für die alten Läufe. Neu:

> On `678cce36ca28a0a8f03e55be4d7041aa4603845b`, after merging `main`: the new test and the `solidcraft-ui-egui` tests of the changed areas (1061 passed, 0 failed, 4 ignored), the `solidcraft-engine` tests of the changed areas (352 passed, 0 failed, 4 ignored).

- Integration status: „`main` is not merged in" stimmt nicht mehr. Neu:

> `main` is merged in at `7b3fec51601caf3d957e150186ee2f4df70f72cc`. In the five source files that conflicted, only the start of each thread differs from `main`.
