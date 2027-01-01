# 44812: Mengen in der Einheit des Designs, Prüfung

**Urteil: kann gepusht werden**, am besten mit dem Testcommit darauf.

- Geprüfter Stand: `59accb1f29efe58d41cc916728153cc6858edb01`, direkt auf dem PR-Kopf `dfe76475b4a35e0fcf622a8e95495b67c8986634`.
- Testcommit: `3234ff846be52310b761a77e22bd866264365715`, direkt auf `59accb1f29`. Er ändert nur Tests in `crates/ui-egui/src/bom_panel.rs` (39 neue Zeilen, keine bestehende geändert).

## Zahlen

Alles lief auf `3234ff846be52310b761a77e22bd866264365715`, Bau ohne debug-assertions, Tests mit `--features solidcraft-io/trust-unknown-source`.

| Prüfung | Ergebnis |
|---|---|
| ui-egui: `bom_panel` (21 Tests, mit allen genannten), `design_properties` (28), `dialogs_assembly::tests::virtual_item_` (2) und die Tests zu Texten und Sprachdateien | 287 bestanden, 0 gescheitert |
| ui-text, alle Tests | 26 bestanden (gelaufen auf `1f33598096`, der sich nur in einem Erwartungswert des neuen Tests unterscheidet) |
| Clippy `--all-targets -D warnings` für solidcraft-ui-egui | sauber |
| `cargo fmt --all -- --check`, `cargo xtask lists`, `cargo xtask ui-containers` | sauber |
| Zusammenführen mit `main` `5415c4e86b6db23f05665442733b44258b204c6e` (neuester hier sichtbarer Stand) | kein Konflikt, das Ergebnis wurde nicht gebaut |

## Gescheitertes

Kein Test des Prüfstands ist gescheitert, deshalb gab es keine Gegenprobe auf `dfe76475b4`.
Der neue Test war im ersten Lauf rot, weil seine Erwartung falsch war: 10 mm / 3 sind 0,13123 in, und Zolllängen bekommen vier Stellen, wenn drei nicht reichen (`length_precision`). Richtig ist `0.1312 in`, nicht `0.131 in`. Am Programm wurde dafür nichts geändert.

## Abdeckung

- Vorhanden waren: mm für Vorschau und Tabelle (`0.70 mm`, Summe `2.10 mm`), Zoll für beide (`1.000 in`) und gebrochene Stückzahlen (`0.1 + 0.2`, `1 / 8`, `1e-9`).
- Es fehlten: ein Wert, der wirklich gerundet wird und dessen Export geprüft ist, und der Wechsel der Einheit bei offener Stückliste.
- Ergänzt: `virtual_item_rounds_only_what_it_shows_in_mm_and_inches` mit `10 mm / 3` und `1 / 3`. Vorschau und Tabelle stimmen in mm und Zoll überein. Der Bericht, CSV, JSON und der Ausdruck in der wieder geöffneten Datei behalten den genauen Wert. Dass der Test bei einem gerundeten Export rot wird, wurde nicht eigens vorgeführt.

Nach dem Lesen des Codes wird der gerundete Text nirgends gespeichert oder exportiert: `amount_label` dient nur der Vorschau in den zwei Dialogen und der Tabelle. Die Felder speichern den Ausdruck, CSV und JSON schreibt `assembly.bom` aus den ungerundeten Zahlen.

## Anmerkungen, kein Hindernis

- Eine sehr kurze Länge steht als null da: unter 0,005 mm zeigt die Liste `0.00 mm`. Sehr kleine Stückzahlen bleiben dagegen sichtbar. Die Tabelle auf der Zeichnung rundet Längen genauso.
- Die Tabelle auf der Zeichnung schreibt Stückzahlen ungerundet (`crates/doc/src/drawing/table.rs`), `0.1 + 0.2` also als `0.30000000000000004`. Der Prüfstand ändert das nicht.

Nicht gelaufen: die ganze Testreihe, UI-Szenarien, `cargo xtask ci`. Bilder wurden nicht gemacht.
