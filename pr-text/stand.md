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
- **45010 (Stechplatte in der Nut einer Welle):** fertig, 8 Commits direkt auf dem Claim `038e7499d603975ff46b78d7b591bdb891df1fd2`:
  1. `5902c2e37fdbc48612495e077c957a38809b2e1b` Kernel: read a turned groove's profile and how far a body reaches from an axis
  2. `7965c3c93bae0e00a3f67780ed309cf9de7c6805` Inspect: add inspect.groove_insert, whether an insert fits a shaft groove
  3. `4448c2d4e8cced28a776c20b24fb9cc76358a29d` Inspect: add the Check Groove Insert dialog
  4. `af365963b028b426c7b342fedd7e471b3b071ba5` Tests: put hostile values into a complete groove insert check
  5. `1e8c5bfbd4cb446de83f9b9e19ea785696d762d6` solidcore: take the point level with a body's farthest one from the kernel
  6. `7e0ffac9eee08a51dc8f82da0ab1d70385869069` Inspect: say what the holder's shank does on a line of its own
  7. `94e050381a791fc7c4ee63cb41e3924636ffca3b` Inspect: put the groove insert's verdict above its numbers
  8. `f9002e98e4ae4959a59eca1bf4fe3a86a5bda75f` Inspect: take a null offset and list the groove check's length fields

  Text `pr-text/45010.md`, sechs Bilder `pr-text/bilder/45010-*.png`, alle angesehen. Was nicht gelaufen ist, steht im PR-Text.
- **45818 (zwölf Bot-Hinweise zu 45010):** alle zwölf trafen zu und sind behoben, ein Commit `b410fd9d7dc9ae3951e054c3e38569a8eec9d0ca` direkt auf `f9002e98e4ae4959a59eca1bf4fe3a86a5bda75f`. Antworten je Hinweis und Testzahlen in `pr-text/45818-hinweise.md`, `pr-text/45010.md` angepasst, neues Bild `pr-text/bilder/45010-way-blocked-1280x720.png`. Nicht gelaufen: Unit-Tests der Engine, volle Testsuite, Windows, macOS, Browser.
- **Fremder Fehler, aufgefallen bei 45010:** `pr-text/issue-chinese-drawing-mixed-fonts.md`. Auf Basis und Release nicht gegengeprüft, Ursache im Code nicht bestätigt.
- **PMI-Entwürfe:** nicht angefangen.

## Offen bei 41263

- Vorher-Bilder: Schritte stehen im PR-Text unter `BEFORE-PICTURE`.
- Der vorhandene Pfeil für Distance bei Surface Extrude ersetzt einen Parameternamen weiter durch die Zahl. Er war nicht Teil des Auftrags, steht aber im PR-Text.
- Zusammen mit 43483 ist nichts geprüft, auch nicht auf Konflikte.
- Nicht gelaufen: volle Testsuite, Web-Bau, Windows, macOS.
- Kein fremder Fehler aufgefallen, der einen eigenen Issue-Text braucht.
