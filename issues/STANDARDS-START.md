# Standards in SolidCraft: what the code does at main 47d91ba1d8

Collected on 2026-12-25 for a research task. Issue texts are in this folder, all open titles in `open-titles.tsv`.

| Area | Where the choice lives today | Values | Default |
|---|---|---|---|
| Tolerances on the model (PMI) | per component, `Annotations::standards` in `crates/doc/src/annotations.rs`, command `annotation.standard` | ISO 1101:2017 with ISO 5459:2024, ASME Y14.5-2018 | not saved; follows the design units: in/ft give ASME, others ISO |
| Tolerances on a drawing | per drawing, `Drawing::gdt_standard` in `crates/doc/src/drawing.rs`, command `drawing.gdt.standard` | the same two | not saved; follows the paper size (see #33961) |
| Numbers on a drawing | per drawing, a whole copy of a `DraftingProfile` (`crates/doc/src/drafting_profile.rs`) | `iso_decimal_point`, `iso_129_1`, `asme_y14_5`, or a profile of its own | `iso_decimal_point`; a template can bring another |
| Projection | per drawing, `Drawing::projection` | first or third angle | see `drawing_settings.rs` and `first_sheet.rs` in `crates/ui-egui/src/drawing_workspace/` |
| Line widths | per drawing, `Drawing::line_group` (ISO 128) | line groups | `LineGroup::DEFAULT` |
| Title block, borders | sheet template | `iso-a*` and ANSI templates | template |
| Weld symbols | per design, `Document::weld_standard`; a preference `weld_symbol_standard` for new welds; `SYMBOL_STANDARDS` in `crates/feature-weld/src/weld.rs` | ISO 2553:2019 A and B, AWS A2.4:2020 | preference, ISO A |
| General tolerance | inside the `DraftingProfile` | a table, none built in | none |

So there are at least five separate choices with three different fallbacks: design units, paper size and a preference. Check this table against the code before you build on it. Threads, holes, fasteners, frame profiles, materials, sheet metal gauges, gears and cables are not in it yet.
