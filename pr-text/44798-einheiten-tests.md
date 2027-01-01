# Prüfung zu PR 44798: Einheiten im Fenster zu Check Machinability

PR: [44798](https://github.com/tangency-labs/solidcraft/pull/44798). Geprüft: `df27590cf72c3b21c66439e219819ed548d94f40` auf `claude/pruefung-44798-einheiten`, direkt auf `2ce1cecdef610bc21b909f3620c796cdbe547e56`.

## Urteil

**Kann gepusht werden, aber nur zusammen mit meinen zwei Test-Commits.** Der Programmcode ist richtig. Allein hat `df27590cf7` zwei rote Tests: Einer kommt aus dem Commit selbst, den anderen bricht schon der PR-Kopf. Beide Fehler liegen in den Tests.

| Patch in `44798-tests/` | Inhalt |
|---|---|
| `0001-milling-units-test.patch` | neuer Fenstertest für mm und Zoll, Korrektur am Test aus `df27590cf7` |
| `0002-keep-button-scroll.patch` | Korrektur am Test zum Knopf Keep |

Beide ändern nur Tests und lassen sich in dieser Reihenfolge mit `git am` auf `df27590cf7` anwenden (geprüft). Sie liegen als Patch hier, weil ich nur auf den Sitzungszweig pushe.

## Zahlen

Gebaut ohne debug-assertions und mit `--features solidcraft-io/trust-unknown-source`.

| Filter in `solidcraft-ui-egui` | `df27590cf7` | mit `0001` | mit `0001` und `0002` |
|---|---|---|---|
| `machinability::` | 3 bestanden, **1 Fehler** | 4 bestanden | in der ganzen Sammlung grün |
| `milling_` | 3 bestanden, **1 Fehler** (derselbe Test) | 5 bestanden | in der ganzen Sammlung grün |
| `message_id_lists_hold_only_message_ids` | nicht gelaufen | bestanden | in der ganzen Sammlung grün |
| `ui_kit_guard_tests::` | nicht gelaufen | 32 bestanden | in der ganzen Sammlung grün |
| `i18n::` | nicht gelaufen | 146 bestanden | in der ganzen Sammlung grün |
| `measurement_ui_tests::` | nicht gelaufen | 36 bestanden, **1 Fehler** | in der ganzen Sammlung grün |
| **ganze UI-Sammlung** | nicht gelaufen | nicht gelaufen | **13.658 bestanden, 0 Fehler**, 61 übersprungen |

Die Zahlen zu `df27590cf7` stammen aus einem Bau, der meinen neuen Test schon enthielt. Ich habe ihn dort nicht mitgezählt.

Clippy `--all-targets -D warnings` für `solidcraft-ui-egui` sowie `cargo xtask fmt`, `lists` und `ui-containers` sind mit beiden Patches sauber. `app-geometry` und `layers` sind mit `0001` sauber. Tests der Engine und wasm32 liefen nicht, der Commit ändert dort nichts.

## Gescheitertes

### 1. `milling_converts_sizes_but_keeps_depth_ratios_unitless`

```
crates/ui-egui/src/machinability/report.rs:126:9
assertion failed: metric.contains("6.350 mm") && metric.contains("12.700 mm")
```

Der Test kam mit `df27590cf7`, auf `2ce1cecdef` gibt es ihn nicht. Er lädt die Sprachtabelle nicht und bekommt statt des Texts den Schlüssel `mill.size`. Einzeln ist er immer rot. In einem gemeinsamen Lauf kann er zufällig grün sein, wenn vorher ein anderer Test die Tabelle lädt. `0001` ergänzt `crate::i18n::install();`.

### 2. `keep_saves_the_value_of_its_row_with_the_design`

```
crates/ui-egui/src/measurement_ui_tests.rs:1124:9
  left: Some(("Distance 1", "distance"))
 right: Some(("Farthest distance 1", "max_distance"))
```

| Stand | Ergebnis |
|---|---|
| Basis des PR `838ec51f497287ec03b78cdeb81dac04f5c0b880` | grün, `measurement_ui_tests::` 33 bestanden |
| PR-Kopf `2ce1cecdef` | **rot**, 35 bestanden, 1 Fehler |
| `df27590cf7` mit `0001` | **rot** |
| mit `0002` | grün |

Der Fehler kommt also aus dem PR, nicht aus der Nachbesserung. Der neue Abschnitt verlängert das Messfenster um eine Zeile. Der Knopf reicht jetzt von y = 875 bis 891, der sichtbare Bereich endet bei 880, und der Testklick geht daneben. Im Programm scrollt man dorthin. `0002` lässt den Test ebenfalls scrollen.

## Abdeckung

| Fall | `df27590cf7` | mit `0001` |
|---|---|---|
| Umrechnung mm und Zoll | nur Funktion, im Einzellauf rot | auch im Fenster |
| Leere Felder mit umgerechnetem Hinweis | **fehlte** | geprüft |
| Zoll-Eingabe kommt als mm beim Befehl an | nur Funktion | im Fenster getippt, am Ergebnis des Befehls geprüft |
| L/D unverändert | nur Funktion | auch im Fenster |

Neuer Test: `milling_fields_follow_the_design_unit_and_reach_the_check_in_millimetres`. Erwartete Werte und ihre Herleitung:

- **Hinweise:** 3, 6, 10 und 1,5 mm geteilt durch 25,4 ergeben 0,1181, 0,2362, 0,3937 und 0,0591 in.
- **Eingaben in Zoll:** Fräser `1/4` ergibt 6,35 mm, Radius `0,2` ergibt 5,08 mm, Wand `3/8` ergibt 9,525 mm.
- **Teil:** Die Tasche ist 19 mm tief, der Eckenradius 1 mm. L/D ist also 19 / 2 = 9,5. Die Grenze 3,5 bleibt ohne Einheit.

**Gegenproben:** Der neue Test ist jeweils rot, wenn die Eingabe, der Hinweis oder der Befund nicht umgerechnet wird oder wenn L/D mit umgerechnet wird.

## Diff

- Im Fenster steht nichts mehr fest in mm. In den Texten zu `mill.` steht kein Ø oder ∅ mehr, in allen Sprachen ⌀ oder das Wort.
- Leere Felder für Radius und Wand bedeuten genau 1,5 mm, auch in Zoll. Der gerundete Hinweis wird nicht verwendet.
- Nach einem Wechsel der Einheit verfällt das Ergebnis.

## Hinweise, nicht blockierend

1. **Der Hinweis zu den Fräsern ist in Zoll abgeschnitten.** `0.1181 0.2362 0.3937` passt in keinem der beiden Layouts ins Feld. In mm passt er mit zwei Nachkommastellen, mit drei im schwebenden Layout nicht mehr. Vorschlag: zwei statt drei Größen zeigen.
2. **Getippte Zahlen wechseln mit der Einheit ihre Bedeutung.** Aus `3` bei mm werden nach dem Wechsel auf Zoll 76,2 mm. Die Beschriftung zeigt die neue Einheit an.

## Adressen

Die drei Code-Commits und meine Patches tragen nur die noreply-Adresse. Der Claim-Commit `bc4814340c0` trägt die private Adresse. Ändern ginge nur mit neu geschriebener Historie, das muss Max entscheiden.
