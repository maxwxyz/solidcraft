# PR 44187: Stapel, Reserve, lange Wände

Commit: `3062a262ac54a7d3cc2049fd0da0f656a98511eb`, direkt auf `c55f39c10ccc8ecf96c3ea5ae2d1e175d91389ba`.

Er liegt als Git-Bundle in `pr-text/44187-stapel.bundle` (Zweig `fix-44187`). Ein `git fetch` aus dieser Datei in einem
Klon, der `c55f39c10c` hat, holt den Commit mit genau diesem SHA. `pr-text/44187-stapel.patch` ist derselbe Commit als
Patch. `main` ist nicht eingemischt.

## Antwort an bherbruck

> Both are in, thank you for the stack and the numbers.
>
> **What stands on a falling part.** Tipped parts are now taken away as fallen and the rest is asked again until nothing more falls. In your stack P0 has -0.5 and P2 to P5 fall with it. What stands has its margin measured without anything that fell, on it or under it, so a box left on one of two supports with its centre over the edge has 0.
>
> In 3000 random stacks of my own (13703 parts) the old code had 57 parts standing with everything under them falling, the new one has none. 114 parts changed from standing to falling. 19 changed the other way: where several parts could be the ones to fall, the solver may now pick others. Parts that fall with their load but would stand without it are still reported as falling.
>
> **Time and Cancel.** The balance now keeps the inverse of its basis instead of the whole table, and friction is first asked only of the parts that fall without it. It asks at every step whether to stop, so Cancel works in the middle of it. All steps of one check share one limit, counted in work and not in time, so the answer doesn't depend on the machine. I left `MOST_CELLS` at 16 million, because this limit is what ends a call now. Past it the answer is still "too many contacts".
>
> One call, release build, 2.3 GHz Xeon, walls I made myself with 1 mm between the bricks of a course:
>
> | Bricks | stands, before | stands, now | last brick falls, before | last brick falls, now |
> |---|---|---|---|---|
> | 48 | 0.004 s | 0.002 s | 0.14 s | 0.003 s |
> | 96 | 0.045 s | 0.008 s | 146 s | 0.013 s |
> | 160 | 0.23 s | 0.060 s | not measured | 0.11 s |
> | 240 | refused after 150 s | 0.15 s | not measured | 0.30 s |
>
> Leaning stacks where something falls again and again: 96 blocks 0.07 s, 160 blocks 0.37 s, 240 blocks 1.3 s.
>
> The whole command on a wall whose last brick is unsupported, in a test build with an unoptimised engine: 96 bricks and 60 steps 2.6 to 3.9 s, 160 bricks and 16 steps 3.1 to 4.1 s, 240 bricks and 2 steps 2.5 s. With 160 or 240 bricks and 60 steps it ends after 6.4 to 7.4 s, and the steps it didn't get to are `unresolved` with "too many contacts".
>
> **Tests:** your stack (in `cad-geom` and through the command), the margin on two boxes of which one falls, 2000 random stacks with a fixed seed, a wall of 160 bricks, a tower that falls piece by piece, and cancelling in the middle of a wall and of the command. The ones for the stack, the margin and cancelling fail without the fix.

## Sätze für die PR-Beschreibung

Was im PR-Text über Stehen, Reserve und Dauer steht, ersetzen durch:

> - A part that rests on one that falls falls with it, also when that one is tipped by what it carries: tipped parts are taken away and the rest is asked again until nothing more falls.
> - The margin of a part that stands is measured without anything that falls, on it or under it.
> - All steps of a check share one limit on the work of weighing up contacts, which ends it after a few seconds. What it didn't get to is `unresolved`. Cancel works while contacts are weighed up.

`Test change:` ist nicht nötig: Kein bestehender erwarteter Wert ist geändert. Bestehende Aufrufe von `standing` in den
Tests haben nur das neue dritte Argument (`Effort`). Den PR-Text selbst konnte ich von hier nicht lesen.

## Was lief

Auf dem Commit:

- `cad-geom`, Tests zu `standing` und `equilibrium`: 24 bestanden, 0 gescheitert. Clippy `--all-targets -D warnings` ohne Befund.

Auf demselben Stand, nur mit dem Wandtest in `cad-geom` noch mit 240 statt 160 Steinen:

- `cad-geom`, alle Bibliothekstests: 1097 bestanden, 0 gescheitert, 1 übersprungen. `cargo check` für wasm32 ist grün.
- `inspect.installation_steps` in der Engine: 36 bestanden, 0 gescheitert, beide neuen dabei. Der Lauf war vor der Anhebung
  der Grenze von 6 auf 9 Milliarden. Danach liefen dieselben 36 mit dem Zeittest, der nicht im Commit ist: 37 bestanden.
- Clippy für `solidcraft-engine` mit `--all-targets -D warnings`: ohne Befund.
- `cargo xtask fmt --check`, `layers`, `app-geometry`, `mesh-decisions`, `lists`: grün.
- Fenster, Tests zu `control_job`, `copy_read_audit` und `tools`: 260 bestanden, 1 gescheitert, 2 übersprungen.
  Gescheitert ist `break_link_runs_off_thread_with_relative_link_and_matches_window_run` (4 statt 2 Auswertungen). Er
  scheitert auf dem unveränderten `c55f39c10c` genauso. Auf dem aktuellen `main` habe ich ihn nicht laufen lassen.

Gegenproben, jeweils nur mit der einen Korrektur entfernt:

- Gekippte Teile nicht neu gefragt: sein Stapel (in `cad-geom` und in der Engine) und die Zufallsstapel scheitern.
- Reserve mit dem, was darunter gefallen ist: der Test zur Reserve scheitert.
- Keine Frage nach Abbruch: die Abbruchtests in `cad-geom` und in der Engine scheitern.

Die Tests zur langen Wand und zum schiefen Turm haben keine eigene Gegenprobe. Dass der alte Code für 96 Steine 146 s
braucht, ist im Messprogramm gemessen.

Nicht gelaufen: `cargo xtask ci` als Ganzes, ein wasm32-Check der App (kein Code der Oberfläche geändert) und die App selbst.

## Zu wissen

- Die Grenze gilt für den ganzen Befehl. Bei sehr großen Wänden mit sehr vielen Schritten bleiben deshalb die späteren
  Schritte offen, zum Beispiel ab 160 Steinen mit 60 Schritten, wenn dabei etwas fällt.
- Im Handbuch steht dazu ein neuer Satz (`docs/book/src/guide/assemblies.md`, "What holds a part").
