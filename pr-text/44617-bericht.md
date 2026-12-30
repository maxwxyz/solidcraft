# Bericht zu PR 44617 (#44276, Status-Pille für Swap Shown and Hidden), drei Hinweise

Commit: `bdd3d3375e8092fbb5cdaf90989d38b685f81172`, ein Commit direkt auf `09e2645363c174900cb0df409a696e619804f0d4`, kein Merge von `main`. Nur auf dem Sitzungszweig `claude/brave-lamport-8gwxv5`. Auf GitHub wurde nichts geschrieben.

1. **5097877524, Marke geht in einer älteren Fassung verloren.** Der Ablauf trifft zu, im Code ist er aber nicht zu beheben. Geprüft mit einem kurzen, nicht übernommenen Test an `NewerFile`: Hat die ältere Fassung noch eine Einstellung in `visibility`, schreibt sie die Marke zurück. Hat sie alles eingeblendet, lässt sie `visibility` weg und meldet `field \`visibility\`` als nicht erhalten. Der Bot verlangt, dass die Marke bleibt, wenn dort das letzte Teil einzeln eingeblendet wird, und dass sie nach Show All verschwindet. Beides ergibt in der älteren Fassung dieselbe Datei, unterscheiden lässt es sich beim Öffnen also nicht. Der jetzige Platz in `visibility` ist der richtige: Es wird alles gezeigt, und der Entwurf öffnet als normale Ansicht. Geändert ist nur der Hinweis in `crates/doc/src/format/pending/swapped-visibility.rs`, der das jetzt genau sagt. Er nennt auch, dass die Marke bleibt, wenn in der älteren Fassung zurückgetauscht wird. Kein neuer Test, weil sich kein Verhalten ändert.
2. **5097877531, Pille steht hinter späteren Analysen.** Trifft zu und ist behoben. Das Tauschen wurde nirgends in die Reihenfolge der Anzeigen eingetragen. Jetzt gleicht jeder Befehl den Eintrag vor und nach dem Lauf mit der Ansicht ab, ebenso die Übernahme einer Berechnung aus dem Hintergrund. Damit sind alle genannten Wege erfasst: Zurücktauschen, das x, Show All, Rückgängig und ein getauscht geöffneter Entwurf. Test: `swap_visibility_status_stands_where_the_swap_began` in `crates/engine/src/cmd/browser.rs`, beide Reihenfolgen, jedes Ende mit neuem Tausch und mit Rückgängig, geöffneter Entwurf, Berechnung im Hintergrund. Er scheitert ohne jede der drei Stellen einzeln und ohne alle zusammen.
3. **5097877538, Zeile „Changes a default“.** Deine Entscheidung, nichts geändert.

Nebenbei gesehen, nur im Code gelesen und nicht durch einen Test belegt: Isolate wird auch nicht in die Reihenfolge eingetragen, das ist auf `main` schon so. Ich habe es hier nicht angefasst.

## Was gelaufen ist

- `solidcraft-engine`, Bibliothekstests mit den Filtern `swap_visibility`, `status`, `isolate`, `schema`, `format`, `visib`, `show_all`, `is_dirty`, `accept_computed`, `scratch`, `undo`, `inspect`, `surface_analysis`: 1240 bestanden, 0 gescheitert, 3 übersprungen (als `ignored` markiert). Der Bau hatte den Stand des Commits und dazu einen vorläufigen eigenen Test zu Isolate. Der scheiterte an meinem falschen Aufruf und ist nicht im Commit.
- `cargo fmt --check` und Clippy (`--all-targets --profile ci -- -D warnings`) für `solidcraft-doc` und `solidcraft-engine`: sauber.
- `cargo xtask` `layers`, `app-geometry`, `lists`, `mesh-decisions` und `scripts/test-format-pending.sh`: bestanden.
- `git merge-tree` gegen `main` bei `bbf3c1b300`: keine Konflikte.
- Nachtrag: Gegen das neuere `main` bei `838ec51f49` gibt es einen Konflikt in `crates/engine/src/lib.rs`, in `execute_registered`. Beide Seiten bleiben: `self.follow_swapped_visibility();` steht vor `let mut out = …`, darunter folgt der neue Block von `main` zum Neubau gespeicherter Körper. `09e2645363` allein hat dort keinen Konflikt.

## Was nicht gelaufen ist

Die Tests von `solidcraft-ui-egui` und das Szenario auf diesem Commit (die Oberfläche ist seit `09e2645363` unverändert), `cargo xtask ci` als Ganzes, der wasm-Bau und eine echte alte Fassung des Programms.

## Geänderte Sätze der Beschreibung

Unter „Rationale“ den Punkt „Saved with the design“ ersetzen durch:

> - **Saved with the design** as `visibility.swapped`, only while swapped (`crates/doc/src/format/pending/swapped-visibility.rs`). The last release opens such a design with its warning about a newer format, shows the same items and keeps the mark when it saves. Once everything has been shown there, it has no visibility left to save and says so, and the design opens as a normal view.

Danach neu:

> - **The pill stands where the swap began**: before an analysis started later, after one started earlier, also after Show All, undo and reopening.

Unter „Validation“ den Kopf auf `bdd3d3375e8092fbb5cdaf90989d38b685f81172` setzen und ergänzen:

> - On `bdd3d3375e`: `solidcraft-engine` library tests (swap, status, isolate, visibility, undo, computations taken over, analyses, schemas, design format): **1240 passed**, 0 failed, 3 ignored. The new test of the pill's place fails with any one of the three places that record the swap taken out. Clippy for `solidcraft-doc` and `solidcraft-engine`: clean. The other results are from `09e2645363`.
