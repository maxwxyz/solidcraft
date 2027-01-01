# Nachprüfung zu PR 45381: Parametername nach Apply mit Thin

PR: [45381](https://github.com/tangency-labs/solidcraft/pull/45381). Geprüft: `acf327e0de8b214482abe5022b0d68b7ae169a22` auf `claude/pruefung-45381-review-0101`, direkt auf `994387998732259124540a81c4a91c063bf14073`.

## Ergebnis

**Die Korrektur ist richtig, ihr Test aber nicht.** Er ist mit und ohne Korrektur rot, und zwar aus einem anderen Grund. So darf der Commit nicht in den PR. Eine zusätzliche Zeile im Test genügt.

## Zahlen

| Filter in `solidcraft-ui-egui` | Bestanden | Fehler |
|---|---|---|
| `profile_offset_` | 9 | **1**, der neue Test |
| `extrude_edit_tests` | 123 | **1**, derselbe Test |
| Größenpfeile, Canvas, Parameterzug, Vorschau | 626, 1 übersprungen | 0 |

| Prüfung | Ergebnis |
|---|---|
| Clippy `--all-targets -D warnings` für `solidcraft-ui-egui` | sauber |
| `cargo xtask fmt`, `lists`, `app-geometry`, `layers` | sauber |

Die ganze UI-Sammlung und wasm32 liefen auf diesem Commit nicht.

## Fehler 1: Der neue Test ist rot

`profile_offset_apply_while_thin_restores_the_name_without_changing_the_parameter`, rot in allen Läufen:

```
crates/ui-egui/src/extrude_edit_tests.rs:2087:5
assertion failed: crate::dialog_pulled_parameter::changes(h.app.dialog.as_ref().unwrap())
```

Der Test scheitert vor dem eigentlichen Prüfpunkt, weil das Ziehen den Pfeil nie erfasst. Nach `offset_view` füllt das Quadrat die Höhe. Mit `gap` = 1 mm steht der Pfeil oben, die Spitze bei (928, 101). Auf dieser Höhe liegt das Menüband, der Knopf `Extrude` steht bei y = 103.

**Vorschlag:** vor `pull_offset(&mut h, 1.0);` herauszoomen.

```rust
    // Fitted to the view, the arrow would stand under the ribbon.
    h.call("ui.scroll", json!({"x":800,"y":550,"delta":-240}));
    h.settle();
```

Mit dieser Ergänzung habe ich beide Richtungen geprüft, nur lokal:

| Stand | Test wie im Commit | Test mit Herauszoomen |
|---|---|---|
| mit Korrektur | rot, Zeile 2087 | **grün** |
| ohne Korrektur (`dialog_pulled_parameter.rs` aus `994387998732`) | rot, Zeile 2087 | **rot**, letzter Vergleich: `"gap = 1.99540415614 mm"` statt `"gap"` |

Damit ist belegt: Nach Apply mit Thin steht wieder `gap` im Feld, und `gap` bleibt 1 mm. Dass Thin den Parameter nicht schreibt, galt schon ohne die Korrektur. Sie behebt nur den stehen gebliebenen Feldtext.

## Fehler 2: Der Pfeil steht unter dem Menüband

Das ist Punkt 4 aus `45381-tests.md`. Dort stand er als Hinweis, jetzt wiegt er schwerer: Es reicht, die Ansicht einzupassen und 1 mm Versatz zu haben. `choose` meidet nur das Fenster von Extrude und den Bildrand, nicht Menüband und Leisten. Im Test war die linke Seite frei. Es betrifft nur den neuen Pfeil aus diesem PR und blockiert nicht, denn Herauszoomen und das Feld unter Advanced gehen. Ich empfehle, es noch im PR zu beheben.

## Diff

- Der Commit ändert `dialog_pulled_parameter.rs` (13 Zeilen neu, 4 weg) und den Test.
- **Außerhalb des Falls ändert sich nichts.** Die neuen Abfragen greifen nur bei Extrude mit Thin. Shell, Dome, Bounding Solid und Extrude ohne Thin laufen wie vorher.
- `994387998732` darunter entspricht genau meinem Patch `45381-korrektur.patch`.

## Adressen

| Commit | Autor und Committer |
|---|---|
| `acf327e0de8b`, `994387998732`, `6a38ee5eee60` | nur noreply |
| `331ed945b7b1294db734579a478c8beb044e6e44` (`claim: #45376`) | **nicht noreply**, beide mit privater Adresse |

Der Claim-Commit ist der unterste Commit des PR und liegt auch auf `codex/sc-45376-profile-offset`. Ändern ließe er sich nur mit neu geschriebener Historie und Force-Push, das muss Max entscheiden. In Dateien und Commit-Texten kommt die Adresse nicht vor, Sitzungslinks auch nicht.
