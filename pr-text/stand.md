# Stand

- **41533 und 41532 (Clippy):** fertig, `pr-text/41533-bericht.md`.
- **44056 (sechs Bot-Hinweise und bherbrucks Kommentar):** fertig, zwei Commits, `pr-text/44056-bericht.md`.
- **44292 (sieben Bot-Hinweise, dazu der Inhalt von 44056):** fertig, drei Commits, `pr-text/44292-bericht.md`.
- **41263 (PR 44506, Griffe der Flächenwerkzeuge):** fertig, zwei Commits direkt auf `a27ed90aa7f5481a3a04de4efb195896331726fe`:
  1. `fd9f4806d7092fd2d1cd02fb94e2119676240f46` (Kernel, Doc, Engine: wo die Griffe stehen)
  2. `021b5bbf12952df47962392eb1abfe11358a5529` (Oberfläche, Tests, Handbuch)

  Text `pr-text/41263.md`, zehn Bilder `pr-text/bilder/41263-*.png`, alle angesehen. `efa0f5cd6bc6eb6aad5b6e7115bd80957bce8398` war ein Zwischenstand und ist nicht zu übernehmen.

- **44849 (Skizze trifft einen gerade noch möglichen Abstand):** fertig, zwei Commits direkt auf `f5bfcea8164ce1e02cf3253b0cb20077b0242100`:
  1. `790ab1a04a287a2c63239ae03e115118b98374ae` (cad-geom: `turning_point`)
  2. `ff449be4a2e730ca96883bb589cc612db95c1272` (Skizzenlöser, Tests)

  Text `pr-text/44849.md`, kein Bild (die Verschiebung beträgt 1e-4 mm). Grenzen stehen im PR-Text: Skizzenteile über 400 Unbekannte, gespeicherte schon gelöste Skizzen, lange gestreckte Ketten.
- **44886 (vier Bot-Hinweise zu 44849):** behoben in `c21095d7bcf9b90302691593169d57c944a3da0b` auf `ff449be4a2e730ca96883bb589cc612db95c1272`, `pr-text/44886-bericht.md`. Offen: Tests und Clippy mit echtem Kernel, Zeitmessung.
- **44506 (neun Bot-Hinweise):** behoben in `3de7128ca0807cd95f265f081efb224384055227` auf `021b5bbf12952df47962392eb1abfe11358a5529`, `pr-text/44506-bericht.md`. **Die Fenstertests sind nicht gelaufen, vorher nicht pushen.**
- **44292:** Dazu lief hier nichts mehr, der Stand ist der aus `pr-text/44292-bericht.md`.
- **45010 (Stechplatte in der Nut einer Welle):** in Arbeit, Zwischenstand, noch nicht übernehmen.
- **PMI-Entwürfe:** nicht angefangen.

## Offen bei 41263

- Vorher-Bilder: Schritte stehen im PR-Text unter `BEFORE-PICTURE`.
- Der vorhandene Pfeil für Distance bei Surface Extrude ersetzt einen Parameternamen weiter durch die Zahl. Er war nicht Teil des Auftrags, steht aber im PR-Text.
- Zusammen mit 43483 ist nichts geprüft, auch nicht auf Konflikte.
- Nicht gelaufen: volle Testsuite, Web-Bau, Windows, macOS.
- Kein fremder Fehler aufgefallen, der einen eigenen Issue-Text braucht.
