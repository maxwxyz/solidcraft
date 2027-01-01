# Eingaben für die zwei Entwürfe aus 0.79.0

Jede Liste im Ordner dieser Dateien ausführen, das Ergebnis mit `--out` speichern.

| Liste | Entwurf | 0.79.0 | neuer Stand |
|---|---|---|---|
| `void-missing-a-face.json` | `repair-void-missing-a-face-0.79.0.sc` | Körper `H`: 4600 mm³, 2040 mm², 12 Flächen, 2 Schalen (auf main `61f7bf0e9a` in der App gemessen) | 1 Körper, 3400 mm³, 2040 mm², 12 Flächen, 2 Schalen |
| `curved-loose-cap.json` | `repair-curved-loose-cap-0.79.0.sc` | Körper `Part`: 4280.998 mm³, 2047.873 mm², 12 Flächen, Kasten und Linse (von der Projektzentrale gemessen) | 1 Körper, 4000 mm³, 1600 mm², 6 Flächen, 1 Schale, eine lose Fläche genannt |

Der Hohlraum kommt ohne STEP-Datei aus: Der Export schreibt dieses Teil als zwei Körper (ein Volumen und eine offene Schale). Nach dem Import gäbe es dann keinen Hohlraum zu reparieren. Die Liste baut dasselbe Teil mit Befehlen, die es in 0.79.0 schon gibt.
