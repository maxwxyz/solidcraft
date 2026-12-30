# 44950: drei Bot-Hinweise

Commit: `c9462a2e59c9cac815fb639f77a43addaa8c3538`, direkt auf `5d07542aa2e34cb43962ac8a128cfe8fe363114d`, nur über den Sitzungszweig `claude/keen-rubin-171tw3` erreichbar. Kein Merge von main. `kept measurements` und `import-cache` sind nicht angefasst.

Alle drei Hinweise treffen zu.

## Je Hinweis

1. 5101257717, `save_job.rs`: Eine Meldung allein hätte die Entwürfe ungespeichert gelassen. Ein einzelnes Speichern läuft ohne Faden schon immer im Fenster weiter, „Save All" macht das jetzt genauso und meldet das Ergebnis wie sonst. Das Fenster steht in diesem Fall so lange still.

   > When no thread can be had, Save All now saves the designs in the window, as a Save of one design already did, and reports the result; test `save_all_without_a_thread_saves_the_designs_at_once`.

2. 5101257706, `placement.rs`: Entschieden wird jetzt nach dem Ergebnis des Starts.

   > The preview now goes by the result of the start, so a wait that ends between two reads no longer leaves it blank; the refused start itself is covered by `a_preview_whose_thread_did_not_start_is_tried_again`, the moment between the two reads can't be hit reliably in a test.

3. 5101257727, `starting.rs`: Der Satz in der Beschreibung stimmte nicht. Über den gemeinsamen `Worker` hatten Bibliothekssuche und -prüfung, der Export von Gesprächen, die Suche nach Wiederherstellungen, der Schrifthinweis und das Bauen der Anzeige-Pipelines den größeren Stapel. Sie haben wieder den Standardstapel. Die zwei Aufrufer, die mit dem Kern rechnen (`stand-up-estimate`, `report-kernel-case`), fordern den größeren ausdrücklich an.

   > Right: library scans, conversation exports and the recovery scan had the larger stack through the shared worker. They have the default stack again, and only the two workers that compute with the kernel ask for the larger one. There is no test, because a thread's stack size can't be read without unsafe code.

## Was das für 44491 heißt

Der Satz in der Beschreibung von 44491, dass Fäden für Dateien und Netz ihre Größe behalten, ist auf `678cce36ca28a0a8f03e55be4d7041aa4603845b` für die Fäden aus Nr. 3 falsch. Er stimmt erst mit diesem Commit. Falls 44491 vorher übernommen wird, sollte der Satz dort eingeschränkt werden:

> Threads that only read files, use the network, handle images or pass on control messages keep their size, except those started through the shared `Worker` (library scans, conversation exports, the recovery scan); #44950 gives these their size back.

## Was lief

Auf dem Commit oben, unter Linux:

- `solidcraft-ui-egui`, Speichern, Exporte, Zeichnungsplatzierung, Fadenhelfer, Bibliothek, Wiederherstellung, Aufstellen, Fehlerbericht: 925 bestanden, 0 gescheitert, 3 ignoriert.
- rustfmt der geänderten Dateien.
- Der neue Test zu Nr. 1 scheitert, wenn der Fehlschlag wie vorher verworfen wird.
- Clippy mit `-D warnings` und `--all-targets` für `solidcraft-ui-egui`, `cargo xtask` `lists`, `layers`, `ui-containers` und `wasm` (61 Crates bauen).

Nicht gelaufen: Engine-Tests (der Commit ändert nur `solidcraft-ui-egui`), `cargo xtask ci`, der vollständige UI-Lauf, macOS und Windows, ein echter Fadenmangel in der laufenden App.

Die früher vorbereitete Zusammenführung von `678cce36ca` in `5d07542aa2` (`a947610dba15f721c643197bac0a47971ef823d1`, ohne Konflikte) ist nach dem neuen Auftrag nicht verwendet, nicht getestet und nicht gepusht.
