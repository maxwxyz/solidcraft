# Bot-Hinweise zu 44985, Kopf bedef04a9a6b87fb91799d88726c6dfff3e1bd07

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material. 5106970727 (Attribution) und 5106970753 (Vorgabe) sind schon beantwortet.

## 5106970729 assets/locales/pending/step-pmi-form.json:7

** Minor** · **Functional Correctness** · **Quick win**

**Qualify the promise that every drawing has a data link.**

In combined mode, an unsupported semantic annotation can still be exported as a drawing without a data record. For example, projected distances use this fallback. The exporter sets `shows` to `None` for these drawings (crates/io/src/step_pmi.rs:735-748).

Say that drawings link to their data **when that data can be written**. Update the translated help strings too.

## 5106970732 crates/engine/src/cmd/file.rs:6837

** Minor** · **Functional Correctness** · **Quick win**

**Calculate lettering size from the bodies STEP actually writes.**

This filter includes selected mesh bodies. The STEP exporter later removes those bodies through `exact_bodies` (crates/io/src/lib.rs:2214-2237, crates/io/src/lib.rs:2410).

A 10 mm solid selects a 0.25 mm lettering height. If the selection also contains a 1,000,000 mm mesh, the calculation selects 700 mm, although STEP omits that mesh. The exported solid’s annotations become oversized.

Calculate the bounds from the same exact-body selection that STEP writes.

## 5106970736 crates/engine/src/pmi_drawing.rs:52

Durchsicht des PR-Managers: am Code bestätigt. 1 mm * 0,025 ergibt 0,025 mm, `text_height` begrenzt nur den Ersatzwert, nicht den Wert aus der Reihe.

** Minor** · **Functional Correctness** · **Quick win**

**Clamp the selected height to `TEXT_HEIGHTS`.**

For a 1 mm part, this returns 0.025 mm. The export reports that value as `text_height_mm` (crates/engine/src/cmd/file.rs:6981), but supplying it as `pmi_text_height_mm` fails the 0.05 mm minimum check (crates/engine/src/schema/file.rs:378-383).

Clamp the selected series value, not only the fallback. Add a 1 mm side to the boundary test.

## 5106970741 crates/engine/src/pmi_drawing.rs:238

Durchsicht: `cargo xtask app-geometry` prüfen. Umziehen, wenn es klein bleibt, sonst im Bericht begründen.

** Trivial** · **Maintainability & Code Quality** · **Poor tradeoff**

**Move the new coordinate computations into solidcore.**

This line computes a centroid in the engine. The new module also scales and translates points (crates/engine/src/pmi_drawing.rs:81) and constructs a leader plane from coordinate differences (crates/engine/src/pmi_drawing.rs:130-132). These new sites have no existing entry in `xtask/app-geometry.txt`.

Put these computations in kernel primitives under `solidcore/crates/solidcore`. Put recipes that only sequence kernel calls under `solidcore/crates/solidcore-ops`. Keep annotation selection and reporting in the engine.

Apply the same boundary to the test helpers: frame reconstruction uses a cross product (crates/engine/src/pmi_drawing_tests.rs:332), and the placement checks calculate distances and rotations (crates/engine/src/pmi_drawing_tests.rs:363, crates/engine/src/pmi_drawing_tests.rs:404, crates/engine/src/pmi_drawing_tests.rs:410). Use solidcore-backed helpers or independent fixed-coordinate fixtures.

As per path instructions, SolidCraft “holds state, selection, commands, settings, history and UI, and computes no geometry.”

## 5106970749 crates/engine/src/pmi_drawing.rs:363

Durchsicht: am Code bestätigt, `sound` verlangt in jedem Satz eine Linie, eine reine Fläche fällt durch. Ob ein echter Bezug das auslöst, mit einem Test zeigen.

** Minor** · **Functional Correctness** · **Quick win**

**Accept valid marks that contain only filled areas.**

A short off-plane datum leader can contain a filled triangle without a stroke. `datum_triangle` deliberately produces that result when the available room does not exceed the triangle height (crates/feature-drawing/src/gdt_leader.rs:55-64).

`boxed` keeps that triangle in a separate marks set (crates/engine/src/pmi_drawing.rs:132-135). This condition then rejects the entire datum drawing because that set has no line. Combined output retains the data and reports the missing drawing. Drawings-only output loses the datum.

Accept a marks set with a nondegenerate filled area or a nonzero line. Keep the finite-coordinate checks.

## 5106970755 crates/io/src/step_pmi.rs:460

Durchsicht: am Code bestätigt, `LineAngle` und der letzte Zweig liefern `drawn_only(Vec::new(), …)`, ohne die Körper zu prüfen.

** Minor** · **Data Integrity & Integration** · **Quick win**

**Check the dimension’s model references before allowing drawing-only output.**

A one-edge length or angle can measure body A while the export selects only body B. These branches return drawable refusals without checking whether A is exported. The recipient gets A’s dimension geometry without A or a related model item.

Combined output lists the annotation as drawing-only, but its reason identifies unsupported data rather than the excluded body. Drawings-only output lists no omission.

Validate the projected references against the exported bodies before this fallback. Preserve drawing-only output when those references belong to the export.

Step by step

1. `sketch.dimension` projects a supplied model edge into the sketch. A single line can produce `LineAngle` or `Length` (crates/engine/src/cmd/sketch.rs:6318-6322, crates/engine/src/cmd/sketch.rs:6492-6508).
2. Export selects body B. The caller removes lost dimensions, but A still exists, so A’s dimension remains (crates/engine/src/cmd/file.rs:6930-6937).
3. **The fallback marks the dimension drawable before resolving its body against the export.** (crates/io/src/step_pmi.rs:457-460)
4. The outcome matcher writes the callout with empty `items`. For this annotation, it increments `drawings` but not `linked` (crates/io/src/step_pmi.rs:735-748).

**Expected** — Exclude the dimension and report that its body is outside the export.

**From code** — Write an unlinked drawing of geometry belonging to the excluded body.

## 5106970761 crates/io/src/step_pmi.rs:652

Durchsicht: am Code bestätigt, die Prüfung auf `projected_height_mm` steht vor der Prüfung der Bezüge.

** Minor** · **Data Integrity & Integration** · **Quick win**

**Check datum availability before the projected-zone fallback.**

If a projected position frame on body B names datum A on an excluded body, this return bypasses the missing-datum check below. The recipient gets a frame with `A` in its text, although A has neither data nor a drawing in the file.

Combined output reports only that projected-zone data is unsupported. That reason hides the unavailable datum. Drawings-only output reports no omission for the frame.

Run the datum checks first. Keep the existing allowance for datums that are drawing-only. Apply the projected-zone fallback only after every required datum is available.

Without a projected height, the same missing datum produces a non-drawable refusal (crates/io/src/step_pmi.rs:654-665).
