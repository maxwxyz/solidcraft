# Gegenprobe zu PR 40339

Frage: Scheitert `focused_only_steps_a_drag_or_type_number_only_during_its_edit` auch ohne die Änderung?

**Ja. Der Test ist auf `main` mit denselben Baueinstellungen ebenfalls rot, mit wörtlich derselben Meldung an derselben Stelle.**

## Baueinstellungen

Beide Läufe: Linux, Profil `dev` mit `opt-level = 0` und `debug = false` für alle Crates, Debug-Assertions an (Vorgabe des Profils `dev`), `RUST_MIN_STACK=67108864`. Die Einstellungen stehen in einer eigenen Datei, die mit `--config` übergeben wird (unten als `fast-t.toml`). Am Repository ist dafür nichts geändert.

## Lauf auf `main`

- Commit: `47d91ba1d84e0b78e2f288ce1e6621805e85f92a`, als Detached HEAD ausgecheckt, Arbeitsbaum ohne Änderungen
- Befehl: `cargo test --config fast-t.toml --locked -p solidcraft-ui-egui --lib -- focused_only_steps_a_drag_or_type_number_only_during_its_edit`
- Ergebnis: nicht bestanden, Exitcode 101

```
running 1 test
test value_step::tests::focused_only_steps_a_drag_or_type_number_only_during_its_edit ... FAILED

failures:

---- value_step::tests::focused_only_steps_a_drag_or_type_number_only_during_its_edit stdout ----

thread 'value_step::tests::focused_only_steps_a_drag_or_type_number_only_during_its_edit' (20060) panicked at vendor/egui/crates/epaint/src/textures.rs:337:9:
Dropped TexturesDelta with 1 unapplied deltas. Deltas need to be handled. If you want to drop this intentionally call `clear` before dropping.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 12616 filtered out; finished in 0.07s
```

## Lauf auf dem Kopf des Zweigs

- Commit: `0242fd6b2edadabdcad6555a6016c4448f7bb5e6`
- Gebaut mit denselben Einstellungen, aber zusammen mit `solidcraft-doc`, `solidcraft-io`, `solidcraft-engine` und `solidcraft-cli`. Das fertige Testprogramm wurde für diese Gegenprobe noch einmal mit dem Testnamen aufgerufen.
- Ergebnis: nicht bestanden, Exitcode 101

```
thread 'value_step::tests::focused_only_steps_a_drag_or_type_number_only_during_its_edit' (16139) panicked at vendor/egui/crates/epaint/src/textures.rs:337:9:
Dropped TexturesDelta with 1 unapplied deltas. Deltas need to be handled. If you want to drop this intentionally call `clear` before dropping.

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 12622 filtered out; finished in 14.18s
```

## Einordnung

Die Meldung kommt aus einem `debug_assert!` in `vendor/egui/crates/epaint/src/textures.rs`. Der Test verwirft die Ausgabe von `ctx.run_ui` mit `let _ =`, und darin liegt noch eine nicht übernommene Textur. Der Zweig ändert `vendor/egui` und diesen Test nicht. Das Profil `ci` im `Cargo.toml` setzt `debug-assertions = false`, dort greift die Prüfung also nicht.

## Zusatz: Kopf ohne diese Debug-Assertion

- Commit: `0242fd6b2edadabdcad6555a6016c4448f7bb5e6`
- Befehl: `cargo test --config fast-t.toml --config 'profile.dev.package.epaint.debug-assertions=false' --locked -p solidcraft-ui-egui --lib -- focused_only_steps_a_drag_or_type_number_only_during_its_edit`
- Ergebnis: bestanden, Exitcode 0

```
running 1 test
test value_step::tests::focused_only_steps_a_drag_or_type_number_only_during_its_edit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 12622 filtered out; finished in 0.14s
```

Abweichung vom Vorschlag: Die Debug-Assertions sind nur für `epaint` abgeschaltet, die Crate mit der Prüfung. In allen anderen Crates blieben sie an. Mit `--profile ci` oder mit überall abgeschalteten Debug-Assertions ist der Test hier nicht gelaufen, das hätte einen vollständigen Neubau gebraucht.
