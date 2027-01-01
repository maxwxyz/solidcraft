# 46155: Hinweise abgearbeitet

Commit `92f5b87a0d64d8fb959a0b5cac10709f57fe4b86`, direkt auf `3ce1ddc3a4796cc42f1247b6be0af083985133f7`, main nicht eingemischt.

## 1. app-geometry

Meine Angabe "bestanden" im PR-Text war falsch. Ich hatte nur die letzten zwei Zeilen der Ausgabe gesehen und den Rückgabewert nicht geprüft. Am alten Kopf endet die Prüfung mit 1 und den vier NEW-Meldungen.

- Die Rechnung liegt jetzt in `solidcore/crates/cad-geom/src/raster.rs`: `sample_weights`, `sample_row`, `TriangleSamples` (Lauf über die Abtastpunkte, Tiefe, Anteile der Ecken unter Perspektive), `blended_point`, `blended_direction`. `image.rs` ruft sie auf und behält Kacheln, Farben und Mischen.
- `admit_projected` zählt mit dem vorhandenen `Mesh::triangle_count`.
- Fünf neue Tests in `cad-geom`. `a_row_span_holds_every_sample_the_test_takes` ist mit der Funktion dorthin umgezogen, mit denselben Formen und Grenzen.
- `xtask/app-geometry.txt`: keine neue Zeile, die zwei veralteten (`projected_pixel_tests`, `raster_pixel`) sind weg.

`cover_triangle` in derselben Datei macht Ähnliches in `f32` für ein ganzes Dreieck am Stück. Beides zusammenzulegen hätte die Bilder geändert, deshalb stehen sie nebeneinander.

Ergebnis mit `f449fcde2c` als `origin/main`, Rückgabewert 0:

    app-geometry: judging what this tree adds to f449fcde2c (merge base with origin/main)
    app-geometry: 2585 sites compute geometry (...)

Keine NEW-Meldung und keine Zeile zu `crates/render/src/job/image.rs`. Die zwei UNLISTED-Zeilen (`feature-weld`) und die LOWER- und STALE-Warnungen zu anderen Dateien standen schon auf main.

## 2. Hinweis 5117145088

Der Hinweis stimmt. Der neue Fall liefert am alten Kopf genau die gemeldeten Werte, `[104, 0, 239, 186]` gegen `[103, 0, 239, 187]`. Die Schichten behalten Farbe und Deckkraft jetzt in `f64`. Der Test zur Reihenfolge prüft 0,1/0,7, 0,7/0,1 und 0,3/0,6, je ohne Hintergrund, auf Schwarz und auf einer Farbe.

Eine Schicht braucht damit 40 statt 24 Byte. Damit der Speicher nicht wächst, werden 131.072 statt 262.144 Schichten auf einmal gehalten: höchstens 9 MiB statt 10 MiB.

### Antwort (englisch)

> Confirmed and fixed in 92f5b87a0d. Red at 0.1 and blue at 0.7 gave exactly the two results you describe. The kept layers now hold colour and opacity in `f64`, as the first pass does, and both passes use the same blend. The order test now compares both orders byte for byte for the opacities 0.1/0.7, 0.7/0.1 and 0.3/0.6, each on no background, on black and on a colour. It fails on the old commit. Fewer layers are kept at a time, so the memory bound goes down from 10 to 9 MiB.

## 3. Gleiche Bilder, wo sich nichts kreuzt

Byte für Byte gleich mit dem alten Rastercode von 0.79.0 (1.600 × 1.200, 2 × 2): die deckende Szene und die durchsichtige ohne Kreuzung. Auch `product_render_output_is_pinned` besteht mit unveränderten Werten.

## Was lief (am neuen Commit)

- `solidcraft-render`: 445 bestanden, 2 ignoriert. Mit `raytrace-cpu`: 944 bestanden, 3 ignoriert. Je einer weniger als vorher, weil ein Test umgezogen ist.
- `cad-geom`: 1.563 Unit-Tests, 3 in `det_bits` und 3 Doctests bestanden.
- Clippy mit `-D warnings`, alle Ziele: `render` (mit und ohne `raytrace-cpu`) und `cad-geom` sauber. Formatierung sauber. `render` baut für wasm.
- `app-geometry`, `layers`, `mesh-decisions`, `lists`, `licences --check`, `ui-containers` und `check_panic_sites.py`: Rückgabewert je 0.

Nicht neu gelaufen: die Tests von `engine` und CLI (zuletzt an `3ce1ddc3a4`), andere Crates, die volle lokale CI. Das Nachher-Bild stammt auch von `3ce1ddc3a4`.

## Geänderte Sätze für den PR-Text

Unter "Change", die Punkte zum Ablauf ergänzen:

> - The maths of a triangle's samples (weights, depth, perspective) moved from the render crate to `cad-geom` (`raster.rs`), with tests there. It is the same arithmetic, so the pictures don't change by it.

Unter "Change", statt des Punktes "Memory is bounded at 10 MiB ...":

> - Memory is bounded at 9 MiB, whatever the size of the image: a tile is worked through in bands of about 262,000 samples, with at most 131,000 layers kept at a time. It is counted in the admission of a job when two or more triangles are transparent. A job within the last 9 MiB of the 384 MiB limit is therefore refused now if it has transparency.

Statt der Zeile "Test change: ...":

> Test change: the comment in `glass_is_sorted_back_to_front_independently_of_body_order` now says what is looked at. `a_row_span_holds_every_sample_the_test_takes` moved to `cad-geom` with the function it tests, with the same shapes and bounds. No expected value changed, and the pinned output of `product_render_output_is_pinned` is the same.

Unter "Validation", statt der Zeile "Commit ...":

> Commit `92f5b87a0d64d8fb959a0b5cac10709f57fe4b86`, Linux, 4 cores, `ci` profile. The `engine` and CLI tests and the "after" picture are from the commit before it, `3ce1ddc3a4`.

Statt des Satzes "Ten new tests ...":

> Ten new tests in the existing `image_tests.rs`, five in `cad-geom` and one in the existing tests of `product_scene.rs`. The first five in `image_tests.rs` were run without the change and failed.

Am Punkt "The reference case ..." anhängen:

> Both orders also give the same bytes for the opacities 0.1/0.7, 0.7/0.1 and 0.3/0.6.

Statt der Ergebniszeile zu `solidcraft-render`:

> - `solidcraft-render`, all tests: 445 passed, 2 ignored. With the feature `raytrace-cpu`: 944 passed, 3 ignored. `cad-geom`, all tests: 1,569 passed, 2 ignored.

Statt der Zeilen zu Clippy und `xtask`:

> - Clippy with `-D warnings`, all targets, for `render`, `engine` (at `3ce1ddc3a4`) and `cad-geom`: clean. Formatting: clean. `solidcraft-render` builds for wasm.
> - `xtask` checks `app-geometry` (against main `f449fcde2c`), `layers`, `mesh-decisions`, `lists`, `ui-containers` and `licences --check`: passed.

Statt der Tabelle unter "Time":

> | scene | before (ms) | now (ms) | picture |
> |---|---|---|---|
> | solid: a ball of 65,536 triangles, a base and a post | 282 | 289 | same bytes |
> | a solid ball behind a see-through block | 194 | 230 | same bytes |
> | two see-through slabs crossing | 490 | 680 | crossing corrected |
> | two see-through balls, 32,768 triangles, overlapping | 383 | 662 | crossing corrected |
> | 40 see-through balls into each other, 92,160 triangles | 5,397 | 17,446 | crossing corrected |
>
> The runs of a scene differ by up to about 50 percent (single slow runs). The fastest runs are 280 and 277 ms for the solid scene and 192 and 204 ms for the second one.
