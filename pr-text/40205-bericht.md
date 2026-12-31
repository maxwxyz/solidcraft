# Bericht zu 40205, Draft Angle Curve (Entwurf 44805)

Fertiger Kopf: `f12a5ac67432717f516b7580fd919039025e3448`. Er liegt linear auf `527fdf2b8f369997c35d79b8e402b620711a3cdd`, dem Kopf von `claude/draft-angle-curve`, und lässt sich dorthin vorspulen. Auf den PR-Zweig wurde nichts gepusht, main nicht hineingemischt.

## Code-Commits, ohne pr-text und Bilder, in dieser Reihenfolge

1. `5f51311d8b5cf03d981fc0c328cbfbaaf98b91f4`
2. `deb708e62d94eddca2f65dd30af4f0797d72395e`
3. `c903a6c5b847090e3973b06d6a85b1062f417ba4`
4. `cac6cc6f13d60077bd0fe5d1b6e39261f4c19406`
5. `99c62c41b7f7c371936fccc232fbb3bd772eaa0d`
6. `68dd5f00f82830ccf99270fb7358bb0c1d15c6c6`
7. `8cea062c711f1c1488f7ebc34feca2d24d8c58e7`
8. `f12a5ac67432717f516b7580fd919039025e3448`

Commit 1 bis 4 sind Zwischenstände und bauen einzeln nicht alle. Geprüft ist der Kopf.

## Was lief

- Der komplette Testcode aller neun geänderten Pakete ist übersetzt: `cargo clippy --all-targets -- -D warnings`, ungekürzt, sauber.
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

- Trim nimmt jetzt 3D-Kurven an. Das überschneidet sich mit 37083. Im PR-Text steht es unter Rationale; ob jemand an 37083 arbeitet, muss vor Ready geprüft werden.
- Die Meldungen nennen Flächen mit ihren internen Namen (`F1:+x`), wie andere Meldungen auch.
- Neuere Stände von main sind nicht auf Konflikte geprüft.
- Nebenbei gefundene Fehler in main: keine.
- Zu 44059: Der Zweig hat mit dem neueren main (838ec51f49) Konflikte in `crates/ui-egui/src/dialogs_surface.rs` und `preselect_tests.rs`.
