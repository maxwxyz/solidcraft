# PR 44760 (#44749) und 44761 (#44750): Angaben zum Abgleich

Von mir gibt es auf dem Sitzungszweig nur die Bilder zu beiden PRs und den Bericht zu 44442. Meine eigenen PR-Texte zu 44749 und 44750 habe ich nie veröffentlicht. Den Text, der jetzt in den PRs steht, kenne ich nicht und kann ihn von hier nicht lesen. Bitte mit den Angaben unten vergleichen.

## Eine Angabe von mir war falsch

In `44442-bericht.md` stand am 30. Dezember um 18:13 UTC, Clippy sei für die Engine-Tests als verkleinerte Datei ohne Befund. Dieser Lauf sagte nichts aus, denn die Datei schaltete alle Lints ab. Ich habe ihn danach mit eingeschalteten Lints wiederholt: kein Befund in den neuen Tests aller drei PRs. Die 13 Meldungen betreffen einen Import und Hilfsfunktionen, die nur in der verkleinerten Datei ungenutzt sind. Falls der Satz in einen PR-Text übernommen wurde, stimmt er jetzt, aber erst seit diesem zweiten Lauf.

## Was wo lief

- Der Probestand bestand aus 44749, 44750 und 44442 samt f98c702e67, auf main 4ef038ed4f. „Mit 44442“ allein ist also zu kurz: Auch der jeweils andere der beiden PRs war dabei.
- Er enthielt zusätzlich einen Schalter, der das alte Verhalten zurückholt. Damit wurde geprüft, dass die neuen Tests ohne die Korrektur scheitern. In den Commits ist der Schalter nicht enthalten, sonst sind die geprüften Quellen gleich.
- Rib- und Web-Tests der Engine: 137 bestanden, 0 fehlgeschlagen. Ohne die Korrekturen scheitern 11, je vier zu 44749 und 44750 und drei zu 44442.
- `solidcore-ops`, Tests von `stop` und `curve`: 65 bestanden. `cad-geom`: 118 bestanden. `solidcraft-kernel-solidcore`: 532 bestanden, ausgewählt nach Wand, To Next, Kurven und `surface_trim`.
- Clippy mit `-D warnings`: `cad-geom`, `solidcore-ops`, `solidcraft-kernel-solidcore`, `solidcraft-kernel` und `solidcraft-doc` mit Tests, auf dem Probestand.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions` und `maths-copies`: auf jedem Zweig einzeln.

Nicht gelaufen: Tests auf 1f0860d715 oder a4e711df96 allein, die Tests von `solidcraft-doc`, die übrigen Engine-Tests, die Fenster-Tests, wasm, Clippy für alle Engine-Tests zusammen (Speicher reicht nicht).

## Was im Text von 44760 stehen sollte

- Eine Wand über den Rand der Platte hinaus bleibt abgelehnt, obwohl Normal sie baut.
- Bei Löchern mit schrägen Wänden sind Vektor und Normal nicht gleich. Der Vektor endet eine halbe Dicke im Loch, Normal läuft bis zur tiefsten Stelle, die seine Strahlen treffen. Bei einer Senkung von 4 auf 0,4 mm sind das 10 mm³ von 8390. Auf einem runden Träger sind es 0,6 mm³ von 12420.

## Was im Text von 44761 stehen sollte

- **Neue Ablehnungen.** Einige Wände, die bisher gebaut wurden, werden jetzt abgelehnt, wenn auf keiner möglichen Seite eine Fläche liegt. Das betrifft auch Fälle außerhalb des Issues: eine Linie zwischen zwei Körpern ohne Boden darunter und eine Linie, die auf einer Platte liegt und über deren Rand läuft. Bisher entstand ein Streifen in halber Wanddicke. Die Projektregel „Valid input never becomes a refusal“ spricht dagegen. Ich halte die alten Ergebnisse für falsch. Ein Maintainer sollte das aber wissen. Mit einer Tiefe lassen sich diese Wände weiter bauen.
- **Eine Linie entlang der Pfostenfläche** hatte dieselbe Ursache und ist mit behoben: 600 statt 240 mm³ im Beispiel.
- **Alte Entwürfe** öffnen wie gespeichert. Die Prüfung meldet das andere Ergebnis. Wird die Wand jetzt abgelehnt, nennt sie auch das Feature und den Grund.
- Die Testdatei `rib-symmetric-beside-a-post-0.77.0.sc` stammt aus einem eigenen 0.77.0-Bau ohne die Korrektur, nicht aus dem veröffentlichten Release.
