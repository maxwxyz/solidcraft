# Review findings of 44608, for reading only

## 5101047274 crates/doc/src/document.rs:10615

** Minor** · **Functional Correctness** · **Quick win**

**New ASME drawings can place standard views outside the drawing space.**

`drawing.create` with `standard_views: true` fits the views before the new drawing receives its design's standard. The fit uses the default border. The ASME border then adds a 5 mm strip on each side, so the drawing space shrinks by 5 mm per side. A view placed within 5 mm of the edge can then fall outside the drawing space or over the title block. `drawing.check` reports the view. The `outside` list in the `create` reply does not, because it is computed before the standard is applied.

The fit keeps most views at least 14.5 mm from the edge. The failure needs the packed fallback, where a view sits less than 5 mm from the edge.

Give the new drawing its design's drawing-level standard before `first_standard_views` runs. Compute the reply's outside list after that point too, so the fit and the check use the same border.

Step by step

1. A design with the ASME standard runs `drawing.create` with `standard_views: true`. (crates/engine/src/cmd/drawing.rs:250-251)
2. The new drawing has no design standard yet, so `plan_standard` resolves the default border and fits the views against that room. (crates/engine/src/cmd/drawing_view.rs:2470-2471)
3. The fit uses the packed fallback, which centres the views with a gap under 5 mm to one edge. (crates/engine/src/cmd/drawing_view.rs, `self_scaled` and `packed`)
4. **`put_drawing` gives the drawing the ASME standard after the fit has already been chosen.** (crates/doc/src/document.rs:10615)
5. The ASME border adds 5 mm to each margin, so the drawing space shrinks. (crates/doc/src/drawing.rs:1355-1363)
6. The view now lies outside the drawing space or over the title block. The reply's outside list was computed before step 4. (crates/engine/src/cmd/drawing_view.rs:2525)

**Expected** — The views fit the drawing space the drawing uses afterward, and the reply reports any view that does not fit.

**From code** — The views are fitted with the default border. The stored drawing is then checked with the ASME border, which is 5 mm smaller on each side.

## 5101047284 crates/engine/src/cmd/design_standard.rs:115

** Minor** · **Data Integrity & Integration** · **Quick win**

**Returning to Automatic can give new welds a different symbol standard.**

When welds exist, switching to Automatic removes the design's weld symbol choice. Existing welds keep their symbols, so they can use a different standard from the design's default. New welds then take `doc.weld_standard`, or the settings default when none is set. Save the effective weld standard before the design choice is removed, but only when welds exist. Undo or an explicit `weld.standard` command repairs the mix.

Step by step

1. A design with no welds is switched to ASME. The switch stores AWS in the design's weld symbol area. (crates/engine/src/cmd/design_standard.rs:85, crates/engine/src/cmd/design_standard.rs:121-126)
2. An AWS weld is created. Weld creation reads the design standard and does not write `doc.weld_standard`. (crates/engine/src/cmd/weld.rs:682-685)
3. **Automatic returns `Welds::Stay`, and the weld symbol area is not carried over.** (crates/engine/src/cmd/design_standard.rs:65-74, crates/engine/src/cmd/design_standard.rs:115)
4. The AWS weld remains unchanged. The next weld has no design standard and takes `doc.weld_standard` or its default. (crates/doc/src/design_standard.rs:232-235, crates/engine/src/cmd/weld.rs:682-685)

**Expected** — Existing and new welds use one standard after the switch.

**From code** — Automatic can leave existing AWS welds beside a new weld with another standard. `weld.standard` rejects this state for the same reason.

Suggested fix

```diff
     if kept(DesignArea::WeldSymbols) {
         chosen.areas.weld_symbols = before.weld_symbols.clone();
+    } else if matches!(standard, DesignStandardName::Automatic) && !s.doc.welds.is_empty() {
+        // The existing welds keep the symbols the design gave them.
+        if let Some(word) = before.weld_symbols.as_ref().and_then(Saved::known) {
+            doc.weld_standard = Some(word.0.into());
+        }
     } else {
         match weld_symbols(s, standard) {
```

## 5101047290 crates/engine/src/cmd/standards.rs:37

** Minor** · **Data Integrity & Integration** · **Quick win**

**Standards reads can rewrite legacy section links before Change.**

`document.standards` is an undoable command, so `crates/engine/src/lib.rs:7105-7108` settles any legacy `Unsettled` section link before the command runs. This happens for a `{}` call, for a `dry_run: true` call, and for the live preview that the Standards window runs when a standard is picked. The settled reading is written into the design with no undo step and no unsaved-change flag. A later save then writes different bytes, although the user has not applied a change. The written value is the reading that the first edit would store. The effect is therefore limited to the saved file and its baseline.

Calls that only read or preview should not run this settle. Keep it for a call that applies `standard` without `dry_run`. A params-dependent gate at the dispatcher follows the existing pattern at `crates/engine/src/lib.rs:7079`.

## 5101047296 crates/engine/src/drawing_view.rs:638

** Minor** · **Functional Correctness** · **Quick win**

**Exclude placeholder views before discarding their exploded-view choice.**

If a drawing’s only view references a deleted exploded view, this reduced key identifies the placed design. The standards report then compares its components even though the drawing shows only a placeholder.

Step by step

1. Create an exploded drawing view, then delete its exploded view. This supported operation retains the reference and produces `no_exploded_view`. (crates/engine/src/cmd/drawing_view_tests.rs:3383-3405)
2. **`parts_choice` discards the deleted exploded-view reference.** (crates/engine/src/drawing_view.rs:637-638)
3. `drawn_components` uses the reduced key to collect placed components. If their annotations use another standard, the report emits `DrawingDiffersFromModel`. (crates/engine/src/cmd/standards.rs:308-325, crates/engine/src/cmd/standards.rs:330-354)

Expected: A placeholder with no model content contributes no compared components.

From code: The report emits a mismatch for content the drawing does not draw.

Check the view’s validity before reducing its key. In particular, exclude references to deleted exploded views.

## 5101047304 crates/ui-egui/src/drawing_workspace.rs:278

** Minor** · **Functional Correctness** · **Quick win**

**Focus the first sheet even when sheet tabs are disabled.**

With `design_sub_tab_sheets=false` and an exact Sheet view showing Sheet 2, this skips `open_in`. The subsequent `select_sheet` is temporary: painting that view selects its recorded Sheet 2 again (`crates/ui-egui/src/drawing_sheet_page.rs:415-437`). Sheet Settings then reads the active sheet (`crates/ui-egui/src/drawing_workspace/panels.rs:1721-1725`).

The Standards link therefore opens settings for the wrong sheet. Focus or open the first sheet’s view whenever an exact Sheet view owns the canvas, independently of tab visibility.

## 5101047307 crates/ui-egui/src/model_annotations.rs:157

** Minor** · **Functional Correctness** · **Quick win**

**Refused model frames vanish from the viewport after an ASME switch.**

After the switch, a symmetry or concentricity frame on the model is not drawn. The frame stays in the design and is listed in the attention list. The PR says unsupported tolerances should stay and be listed. Decide whether a refused model frame must still be drawn. If it must, draw it in a readable form with a needs-attention mark. If it need not, state in the preview that the frame is not drawn on the model until it is changed. Do not pin a standard on each frame, because one component would then mix standards.

Step by step

1. The user selects ASME for the design. The switch sets the design standard without pinning model tolerances that are not kept. (crates/engine/src/cmd/design_standard.rs:51-52, 96-97)
2. The renderer resolves each plane frame in the component's standard. (crates/ui-egui/src/model_annotations.rs:157, 188)
3. **The frame fails validation under ASME.** Symmetry and concentricity are rejected for ASME Y14.5-2018. (crates/geom/src/gdt.rs:236-239, 320-321)
4. The renderer returns from `add` before it pushes the frame. (crates/ui-egui/src/model_annotations.rs:161)

**Expected:** The refused frame is drawn with a needs-attention mark, or the preview states that it is not drawn on the model.

**From code:** The frame is listed as needs attention. It is not drawn on the model.

Suggested fix

The required outcome is not yet decided. Either keep a refused frame visible with a needs-attention mark, or change the preview text to say that the frame is not drawn on the model. Choose one before changing the code. Do not pin standards per frame.

## 5101047314 crates/ui-egui/src/parts_gallery.rs:82

** Minor** · **Functional Correctness** · **Quick win**

Changes a default: **Preserve the gallery’s reset behavior in Automatic.**

Open the gallery in an Automatic millimetre design, select Inch, close it, change the units to centimetres, and reopen it. Before this change, the unit-string change resets the filter to Metric. Now both units resolve to `FirstChoice::Metric`, so this guard retains Inch and hides metric families.

Keep the previous unit-change reset when no design standard was chosen. No setting preserves that behavior now. The supplied PR description has no `Changes a default:` declaration.

As per path instructions, “don't change anyone's existing UX defaults unless the change is purely additive and belongs in the application.”

_Source: Path instructions_

## 5101047322 crates/ui-egui/src/sheet_rule_library.rs:204

** Minor** · **Functional Correctness** · **Quick win**

Changes a default: For an Automatic design with units stored as `inch`, the sheet library previously opened on gauges. It now opens on metric thicknesses because `first_choice()` recognizes `in` but not `inch` (crates/doc/src/design_standard.rs:223-227). Users can select gauges manually, but that does not preserve the default for the next dialog. The supplied PR description does not state a `Changes a default:` value.

Preserve the `inch` alias in the Automatic fallback. As per path instructions, “don't change anyone's existing UX defaults unless the change is purely additive and belongs in the application.”

_Source: Path instructions_

## 5101047332 crates/ui-egui/src/standards_window.rs:88

** Minor** · **Functional Correctness** · **Quick win**

**Allow saving the standard when an area is kept.**

Start with a millimetre design on Automatic, an ANSI drawing, and an explicit ISO weld standard. Choose ISO, then untick Drawings. The remaining outcomes are Unchanged, but saving ISO still pins the model standard and first choice against later unit changes.

This condition disables Change because one outcome is Kept. The command permits this choice and saves its identifier (`crates/engine/src/cmd/design_standard.rs:96`). Do not let a Kept outcome veto a different saved standard.

## 5101047345 crates/ui-egui/src/standards_window.rs:651

** Minor** · **Functional Correctness** · **Quick win**

**Select the frame’s sheet before opening its editor.**

If the unsupported frame belongs to Sheet 2 while Sheet 1 is shown, `show_drawing` leaves Sheet 1 active. `edit_object` opens the GD&amp;T editor, but its initialization only records the frame’s view and fields; it does not select that view’s sheet (`crates/ui-egui/src/drawing_workspace/gdt.rs:365-405`).

Show therefore leaves the frame’s sheet off screen. Resolve the sheet from the frame’s view and focus that sheet before opening the editor.

## 5101047354 docs/book/src/guide/files.md:924

** Minor** · **Functional Correctness** · **Quick win**

**Document the saved first-choice precedence.**

If a millimeter design switches to ASME, Insert Part starts with Inch, not Metric. `Document::first_choice` resolves the saved choice before units (crates/doc/src/design_standard.rs:223-227), and Insert Part uses that result (crates/ui-egui/src/parts_gallery.rs:81-84).

State that the system follows the saved first choice when present and otherwise follows the design's units.

