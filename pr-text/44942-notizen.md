# Übergabe 44942 (Viergelenk an Zielpunkte anpassen, Entwurf 45077)

Stand der Sitzung, die 44939 bearbeitet. Alles hier darf geändert oder verworfen werden.

## Code

| Commit | Inhalt | Stand |
|---|---|---|
| `26e09d4893a9a813e431a11f613d07e3b4ff1175` | `solidcore/crates/cad-geom/src/four_bar.rs` und die `mod`-Zeile in `lib.rs` | gebaut, 10 Tests bestanden (`cargo test -p cad-geom --lib four_bar` in `solidcore`). Clippy lief dafür noch nicht |
| `84db3bab519a46667481c8db09b36d20bed89c77` | `crates/engine/src/schema/linkage_targets.rs` | nur Entwurf: nicht in `schema/mod.rs` eingetragen, nie übersetzt |

Beide sitzen auf `cb32a1f3bc45f11ee3c069d327034b0012bab2f9`, dem Kopf von `claude/four-bar-target-points`. Erreichbar über den Sitzungszweig `claude/fervent-ride-nfscau` (zweiter Elternteil).

## Was die Rechnung schon kann

- `FourBar::pose(input)`: geschlossene Lösung mit festem Zweig, Übertragungswinkel, Marker.
- `FourBar::between([von, bis], start, &Rules)`: `Yes`, `No(Why, input)` oder `Open(input)`. Schließung, Zweig und Übertragungswinkel werden aus den Extremen des Abstands bestimmt, nicht aus Stützstellen. Gelenkgrenzen (`Rules::turns`) laufen über Schritte, deren Weite aus der größten möglichen Drehgeschwindigkeit folgt. `Open` heißt: Totpunkt, danach ist der Zweig nicht belegbar.
- `FourBar::of_members`: liest die Maße aus den Gliedern, wie sie stehen. `None` in gestreckter Lage.
- `Family`: wie sich das Viergelenk mit den gewählten Maßen ändert (linear). `explains` prüft, ob ein nachgerechneter Entwurf dazu passt.
- `search`: Raster über die Bereiche, danach gedämpfte Gauß-Newton-Schritte in den Grenzen. Ziele mit und ohne Eingangswinkel, Reihenfolge bleibt erhalten. Die Antwort sagt, wie viel gesucht wurde (`tried`, `running`, `whole`) und bei unlösbar, welches Ziel nie erreicht wurde (`blocked`).

Beide Referenzfälle sind Tests: 15 bis 25 mm findet 20 mm, 15 bis 18 mm lässt an jedem Ziel 2 mm Fehler (20 mm weniger Armlänge, da sich der Koppelpunkt um genau einen Arm verschiebt).

## Plan für den Rest

1. **Befehl `linkage.targets`**, ändert den Entwurf nicht. Ablauf: Schleife aus dem angetriebenen Gelenk und dem Koppelglied des Markers bestimmen (vier Drehgelenke, Achsen parallel), Entwurf auf einer Kopie an den Start fahren, `FourBar` lesen, je Maß eine Kopie mit geändertem Wert lesen (`Family::new`), suchen.
2. **Jeden Kandidaten am echten Entwurf nachspielen:** Kopie, `parameters.change {changes}`, fahren, Fehler an den Zielen messen, mit der Rechnung vergleichen. Weicht der Löser von der Rechnung ab, ist das der Zweigsprung aus 40912: melden, nichts daran ändern.
3. **Übernahme** braucht keinen neuen Befehl: `parameters.change {changes: {…}}` setzt mehrere Maße in einem Undo und lässt Studien stehen.
4. **Verbundene Maße:** eine Liste von Parametern mit einem Wert, oder beide Arme mit `length: "arm"` in `linkage.layout`.
5. **Fenster:** vorhandene Zeilen von Motion Trace für die Bewegung, Vorschau über `parameters.change` plus `joint.drive` im Vorschauweg.
6. Vorzeichen: Ein positiver Gelenkwert dreht die B-Seite um die z-Achse der A-Seite gegen den Uhrzeigersinn. Liegt der angetriebene Arm auf der A-Seite, die Normale umdrehen. Das ist aus dem Code gelesen, noch nicht getestet.

## Berührung mit 44939

44939 ändert `crates/engine/src/cmd/motion.rs` (`sample_trace` ruft neu `sample_path`, das auch Grenzen meldet und die Endstellung zurückgibt) und `crates/ui-egui/src/dialogs_trace.rs` (`motion_rows` und `update` für andere Fenster nutzbar). Neu sind `crates/engine/src/cmd/linkage.rs` und `schema/linkage.rs` mit `PoseValue`, das der Schema-Entwurf mitbenutzt. Zwischenstand: `3037812cc2c27324107df3e53f0710eb60de52e1`, die Bibliothek ließ sich übersetzen, die Tests laufen gerade zum ersten Mal.

Wer unabhängig von 44939 bauen will, legt das Viergelenk im Test von Hand an: drei Komponenten mit je einer Skizze, vier Drehgelenke auf Skizzenpunkten.
