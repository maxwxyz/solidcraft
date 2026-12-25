# Show in one place which standard applies to which part of a design

### What are you trying to do

I want to know by which rules my design is read before I send it to a supplier: tolerances on the model, drawings, weld symbols, fasteners.

Today I have to look in several places, and most don't say where their answer comes from. The defaults follow three different things:

| Part of the design | What decides when nobody chose | Code |
|---|---|---|
| Tolerances on the model | the design's units | [`annotations.rs:211`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/annotations.rs#L211) |
| Tolerances and number style on a drawing | the size of the first sheet | [`gdt.rs:268`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/gdt.rs#L268) |
| Weld symbols of a new weld | a personal setting | [`dialogs_weld.rs:910`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/dialogs_weld.rs#L910) |
| Fasteners and sheet thickness offered first | the design's units | [`parts_gallery.rs:90`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/parts_gallery.rs#L90) |

So an inch design has ASME tolerances on the model and ISO tolerances on its first drawing, because a new drawing starts on ISO A3. Nothing in the window says so.

### How you imagine it working

One more row under **Document Settings** in the Browser, next to Units and Precision. It opens a normal window that only shows things. Draft, not a screenshot:

```text
+-- Standards ---------------------------------------- x -+
| Automatic: ASME, from units (in)                        |
|                                                         |
| ! 1 thing doesn't match                                 |
|   Drawing 1 reads by ISO, the model by ASME.    [Show]  |
|                                                         |
| RULES                                                   |
| Tolerances, model    ASME Y14.5-2018     from units (in)|
|   Bearing cap        ISO 1101:2017       chosen here    |
| Weld symbols         ISO 2553:2019 A     chosen here    |
| Weld limits          ISO 5817            from symbols   |
|                                                         |
| DRAWING 1                                               |
| Tolerances           ISO 1101:2017       from paper (A3)|
| Numbers              ISO, decimal point  from paper (A3)|
| Projection           Third angle         chosen here    |
|                                                         |
| FIRST CHOICE FOR NEW PARTS                              |
| Fasteners            Inch                from units (in)|
| Threads, holes       ISO metric          fixed          |
+---------------------------------------------------------+
```

- Each row has the area, the standard with its edition, and where it comes from.
- A click opens the place where that value is set today.
- Components and drawings are listed only where they differ from the design.
- Mismatches are listed on top: a drawing and its model read by different standards, a drawing whose number style and tolerances differ, a drawing whose weld symbols differ from the design's welds.
- An area SolidCraft has only one version of says **fixed**. That is more honest than leaving it out.
- In a small window the source moves under the value, and the list scrolls.

**Command.** `document.standards` returns the same list: `area`, `value`, `edition`, `source`, the ids it applies to, and `findings`. It uses the words `chosen` and `units` for the source, as #39564 does for tolerances. It changes nothing and makes no undo step.

**Saved in the design:** nothing.

### How to check

- [ ] A new inch design with one dimension on the model and one default drawing lists ASME `units` for the model, ISO `paper` for the drawing, and one finding.
- [ ] A millimetre design with one default drawing has no finding.
- [ ] After `annotation.standard` for one component, only that component is listed separately, with source `chosen`.
- [ ] Opening the window and calling the command leave the saved file byte for byte the same.
- [ ] The window and the command show the same list. The window is usable at 1280 × 720 and 800 × 600 and with the keyboard only.

### Depends on

Nothing. It can start now. #39564 adds the source and edition for tolerances on the model and can be reused. If that isn't merged yet, the window can work them out from the saved choice.

### Related

Part of the "Standards" collecting issue. #36548 (tolerances on the model), #27003 (one choice for drawings), #24180 (welds).

Checked by reading `main` at `47d91ba1d8`.
