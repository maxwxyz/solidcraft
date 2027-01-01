# Nachprüfung zu PR 45381: Pfeil neben Menüband und Leisten

PR: [45381](https://github.com/tangency-labs/solidcraft/pull/45381). Geprüft: `e35229a50750636a2485b5e3b44a427a3441fccc` auf `claude/pruefung-45381-ribbon-0101`, direkt auf `994387998732259124540a81c4a91c063bf14073`.

## Ergebnis

**Die Änderung wirkt und der Test zu Thin und Apply ist grün. Ein älterer Test des PR ist dadurch aber rot.** Das Programm verhält sich dort richtig, der Test braucht einen anderen Startzoom. Ohne diese Anpassung sollte der Commit nicht in den PR.

## Zahlen

| Filter in `solidcraft-ui-egui` | Bestanden | Fehler |
|---|---|---|
| `profile_offset_` | 9 | **1**, der Zoomtest |
| `extrude_edit_tests` | 123 | **1**, derselbe Test |
| Größenpfeile, Canvas, Parameterzug, Vorschau | 626, 1 übersprungen | 0 |

Clippy `--all-targets -D warnings` für das Crate sowie `cargo xtask fmt`, `lists`, `app-geometry`, `layers` und `ui-containers` sind sauber. Die ganze UI-Sammlung und wasm32 liefen auf diesem Commit nicht.

## Fehler: Der Zoomtest ist rot

`profile_offset_arrow_keeps_its_side_while_zooming_and_typing`:

```
crates/ui-egui/src/extrude_edit_tests.rs:2149:9
assertion `left == right` failed: zoom step 0
  left: [-1.0, 0.0]
 right: [0.0, 1.0]
```

Der Test beginnt mit eingepasster Ansicht und zoomt im ersten Schritt hinein. Gemessen:

| Stand | Spitze unten | Griffläche bis | History ab |
|---|---|---|---|
| eingepasst | y = 937,0 | 947,0 | 949,0 |
| nach Schritt 0 | y = 948,3 | **958,3** | 949,0 |

Der Pfeil wechselt also zu Recht auf die freie linke Seite.

**Vorschlag:** im Test nach `open(&mut h);` und vor `let first = offset_side(&mut h);` herauszoomen.

```rust
    // Fitted to the view, the first step inward would put the arrow under a panel.
    h.call("ui.scroll", json!({"x":800,"y":550,"delta":-120}));
    h.settle();
```

Damit ist der Test grün. Er fängt auch weiterhin den alten Fehler: Mit `BETTER` = 1,0 ist er in Schritt 2 rot.

## Gegenproben

| Stand | Test zu Thin und Apply | Grund |
|---|---|---|
| Commit unverändert | grün | |
| `dialog_pulled_parameter.rs` aus `994387998732` | **rot**, Zeile 2104 | `"gap = 2.00000017769 mm"` statt `"gap"` im Feld |
| `profile_offset.rs` aus `994387998732` | **rot**, Zeile 2088 | `offset arrow hidden at [928.5 101.3]`, also unter dem Menüband |

Beide Male ist der Grund der richtige.

## Diff

- **Andere Pfeile bleiben unverändert.** `choose` dient nur dem Profilversatz. Reihenfolge, Bewertung und der Abstand zum Fenster von Extrude sind gleich geblieben.
- **Wo nichts verdeckt ist, steht auch dieser Pfeil wie vorher.** In der App mit 15 bis 42 Punkten je mm verglichen, acht Stufen, gleiche Lage.
- **Ist jeder Platz verdeckt, erscheint kein Pfeil.** Das Feld unter Advanced bleibt. Ein laufender Zug behält seine Seite, auch über einer Leiste.
- `dialog_pulled_parameter.rs` ist gleich wie in `acf327e0de8b214482abe5022b0d68b7ae169a22`.
- Autor und Committer tragen die noreply-Adresse.

## Hinweise, nicht blockierend

1. **Loslassen über einer Leiste:** Zieht man den Pfeil über die History und lässt los, springt er samt Wertfeld auf eine freie Seite. Vorher blieb er unter der Leiste. Wert und Eingabe bleiben erhalten.
2. **Kein Pfeil bei teilweise freiem Platz:** Bei 60 Punkten je mm lag die Spitze links knapp unter dem Browser, nur ein Teil der Griffläche war verdeckt. Vorher stand dort ein Pfeil, jetzt keiner.
3. **Ansichtsleiste unten:** Sie zählt nicht als verdeckt. Der Pfeil kann darunter stehen, ist dort aber sichtbar und ließ sich bei allen drei Versuchen greifen.

## Bilder

Eingepasstes Quadrat mit 10 mm, Profilversatz `gap` = 1 mm, Fenster 1280 × 720.

| Bild | Lage des Pfeils |
|---|---|
| `45381-bilder/eingepasst-vorher.png` | unten, Spitze (768, 698), unter der History |
| `45381-bilder/eingepasst-nachher.png` | links, Spitze (484, 414), frei |

Das Bild vorher stammt aus `9930bcf95f418d884d8bc4890e8894e316d64402` mit `45381-korrektur.patch`. Der Code ist derselbe wie in `994387998732`.
