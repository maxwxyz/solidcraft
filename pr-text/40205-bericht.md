# Bericht zu 40205, Draft Angle Curve (Entwurf 44805)

Fertiger Kopf: `1cbc73e284af31ff46f433d1bef159cefb0c599a`. Er liegt linear auf `527fdf2b8f369997c35d79b8e402b620711a3cdd`, dem Kopf von `claude/draft-angle-curve`, und lässt sich dorthin vorspulen. Auf den PR-Zweig wurde nichts gepusht, main nicht hineingemischt.

## Code-Commits, ohne pr-text und Bilder, in dieser Reihenfolge

1. `5f51311d8b5cf03d981fc0c328cbfbaaf98b91f4`
2. `deb708e62d94eddca2f65dd30af4f0797d72395e`
3. `c903a6c5b847090e3973b06d6a85b1062f417ba4`
4. `cac6cc6f13d60077bd0fe5d1b6e39261f4c19406`
5. `99c62c41b7f7c371936fccc232fbb3bd772eaa0d`
6. `68dd5f00f82830ccf99270fb7358bb0c1d15c6c6`
7. `8cea062c711f1c1488f7ebc34feca2d24d8c58e7`
8. `f12a5ac67432717f516b7580fd919039025e3448`
9. `1cbc73e284af31ff46f433d1bef159cefb0c599a` nimmt den Trim-Teil zurück

Commit 1 bis 4 sind Zwischenstände und bauen einzeln nicht alle. Geprüft ist der Kopf.

## Was lief

- Der komplette Testcode aller neun geänderten Pakete ist übersetzt: `cargo clippy --all-targets -- -D warnings`, ungekürzt, sauber. Nach der Rücknahme neu gelaufen für `solidcraft-doc`, `solidcraft-engine` und `solidcraft-ui-egui`.
- `cargo xtask i18n --check` mit Befehlsliste: bestanden. Alle neuen Texte liegen in ar, he, ja, vi und zh vor, dazu in de und ko.
- Die Testläufe mit Zahlen stehen in `40205.md`.
- 9 Fehlschläge im Integrationstest der Engine, alle `sheet_3d_first`, alle in `tests/KNOWN_FAILING_TESTS`.

## Was nicht lief

- Ausgeführt wurden bei Kern, Engine und Oberfläche nur die Prüfungen der betroffenen Dateien. Übersetzt ist alles, ausgeführt nicht.
- Vom Adapter liefen die Filter `draft`, `trim`, `split` und `isopar`, von `solidcore-ops` nur `draft_curve`.
- Nicht gelaufen: `cargo xtask ci` als Ganzes, `cargo xtask wasm`, die Kernfälle, Windows und macOS.
- Die Release-Datei 0.77.0 war nicht ladbar. Das Vorher-Bild stammt aus einem Bau mit Versionsnummer 0.77.0 ohne diese Änderung (Zweig von 40206; dieser Zweig ändert das gezeigte Menü nicht).
- Die Issues 40208, 37083, 34067, 36473 und 30366 waren von hier nicht lesbar. Gelesen wurde nur der Text in `auftrag/40205.md`.

## Offene Punkte

- Trim ist wieder wie vor dem Zweig. `document.rs`, `eval_surface.rs`, `cmd/surface.rs` und `schema/surface.rs` sind gleich der Basis `527fdf2b8f`, `trim-3d-curves.rs` ist weg. In `eval.rs` bleiben nur die zwei Zeilen für die neue Verknüpfung.
- Zusätzlich angepasst: Der Hilfetext in acht Sprachen und zwei Kommentare sagten, Trim nehme die Kurven. Das stimmt ohne den Trim-Teil nicht mehr. Dabei wurde im koreanischen Text eine Partikel berichtigt.
- Der zweite Trim-Test, `trim_says_which_3d_curves_it_does_not_take`, ist mit entfallen, er prüfte dieselbe Änderung.
- Der PR-Text sagt weiter `Fixes #40205`, obwohl der Punkt zu Trim offen bleibt. Beim Zusammenführen würde das Issue damit geschlossen. Soll es bis 37571 offen bleiben, muss dort `Part of #40205` stehen.
- Die Meldungen nennen Flächen mit ihren internen Namen (`F1:+x`), wie andere Meldungen auch.
- Mit dem neueren main gibt es laut Projektzentrale einen Konflikt in `crates/kernel/src/lib.rs`, der bleibt. Von hier nicht nachgeprüft.
- Nebenbei gefundene Fehler in main: keine.
- Zu 44059: Der Zweig hat mit dem neueren main (838ec51f49) Konflikte in `crates/ui-egui/src/dialogs_surface.rs` und `preselect_tests.rs`.
