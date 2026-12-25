# Texts use typed stand-ins such as "deg", "+/-" and "..." instead of the proper signs

## What happens

Many readouts, messages and catalog texts use what is easy to type instead of the sign itself, often beside the right one:

| Shown | Should be | Example |
|---|---|---|
| `45 deg` | `45°` | Parameters, Value column; the joint slider; `more than 0 deg` in messages |
| `20.0 mm x 40.0 mm` | `20.0 mm × 40.0 mm` | list of rolls in a sheet metal flat pattern, custom sheet size, picture size on the start page |
| `+-`, `+/-` | `±` | message when an inserted DXF has an arc that is almost straight |
| `...` | `…` | `Open library...`, `Trace Region...`; 14 English texts against several thousand with `…` |
| `N m`, `N m s/rad` | `N·m`, `N·m·s/rad` | joint dynamics |
| `mm2`, `mm3`, `g/cm3` | `mm²`, `mm³`, `g/cm³` | messages |
| `<=`, `>=`, `!=` | `≤`, `≥`, `≠` | messages, formula help |
| `1.17e-5` | `1.17 × 10⁻⁵` | material card, expansion coefficient |
| `0-255`, `0-1` | `0–255`, `0–1` | colour picker tooltip |
| `0.1"`, `0.5"` | `0.1 in`, `0.5 in` | end plate snap steps |
| `(-12.5, -0)` | `(−12.5, 0)` | message for press-in hardware on a hole at y = 0 |
| `from -256 to 256` | `from −256 to 256` | three texts with a hyphen before a number |

## How to see it

1. Parameters: add `tilt` = `45 deg`. The Value column shows `45.0000 deg`, while plain angle fields show `45°`.
2. Drive Joints on a part with a revolute joint: the slider's value ends in `deg`, the limits below it have `°`.
3. Joint Dynamics: the units beside the fields read `N m` and `N m s/rad`.
4. `signs/beispiele/04-andere-zeichen.json` produces some of the messages without the window.

## Expected

The proper sign wherever a person reads the text. What people type stays free: `deg`, `x`, `*` and `<=` in input are not touched. Catalog keys, names of threads (`M5x0.5`), profiles and sheet rules, and stored text stay as they are.

## Where in the code

`signs/bericht.md`, section 5, has every place with its line. The main ones:

- **`deg` in readouts:** `crates/ui-egui/src/params_dialog.rs:505`, `timeline_2d/assembly.rs:86`, `dialogs_coupling.rs:197-199`, `tool_form/motion_controls.rs:7-16`, `dialogs_assembly.rs:4544, 5615`.
- **`deg` in messages:** `crates/doc/src/document.rs:11292`, `parting_draft.rs:1165`, `crates/kernel-api/src/sweep.rs:170`, `crates/feature-cam/src/lib.rs`, `crates/feature-mesh-fit/src/untessellator/validate.rs:97, 110`, `crates/engine/src/cmd/limit_warnings.rs:25`, `cmd/joints.rs:2743, 3715`.
- **`x`:** `crates/ui-egui/src/dialogs_sheet.rs:1822`, `home.rs:305`, `agent_cursor.rs:116`, `crates/geom/src/drawing_sheet.rs:416`, `crates/doc/src/drawing/hole_callout.rs:2207` and `crates/doc/src/drawing/hardware_callout.rs:109` (`(x2)`, only in a command's reply).
- **`+-` and `+/-`:** `crates/sketch/src/model.rs:1480, 3177`, `crates/doc/src/frame_cope.rs:228`, `render_job.rs:425`, `render_resources.rs:592`, `crates/feature-cam/src/lib.rs:139`, `crates/engine-cam/src/lib.rs:165`, `crates/render/src`.
- **`...`:** 14 English catalog texts, 373 over all languages, `crates/engine/src/title_block_text.rs:286` (printed in the title block), `crates/ui-egui/src/browser.rs:5101`, `dialogs_library.rs:179, 235`, `dialogs_weld.rs:896`.
- **Units:** `crates/ui-egui/src/dialogs_assembly.rs:2357`, `crates/feature-cell-grid/src/sketch.rs:440, 451`, `crates/io/src/catalog/entry.rs:120`, `crates/engine/src/cmd/generator.rs:397`.
- **`-0`:** `crates/doc/src/sheet_hardware.rs:33`.
- **Exponents:** `crates/ui-egui/src/material_card_review.rs:130`, `brush_3d.rs:153`, `surface_types_view.rs:245`, `forms_prototype/diagnostics.rs:373`.

## Proposal

1. Change the texts at these places. In the catalogs only the values change, the keys stay, also where the key is the English text.
2. Extend `cargo xtask lists`, which reads every catalog already, with a check for `...`, `+/-`, `mm2`, `mm3`, `cm3` and a hyphen used as a minus sign. Names of standards and threads need a rule or a short list of exceptions.
3. Leave the text of formula fields (`45 deg` in Move, Extrude and others) for a separate decision. That text is stored in the design. Older versions can read `45°`, but it changes what new designs contain, and many tests expect `deg`.

The scripts and MCP replies that carry these messages change with them. `crates/mcp/src/mesh_warnings.rs:58` reads numbers out of warning texts and has to be checked.

Changes a default: no

## Done when

- [ ] The places in section 5 of the report show the proper signs, except those listed there as staying.
- [ ] `cargo xtask lists` fails on a catalog text with `...`, `+/-`, `mm2` or a hyphen as minus.
- [ ] Tests that hold the old texts are updated, among them `crates/engine/src/cmd/sketch_import.rs:4577` and `crates/sketch/src/tests.rs:1071`.
- [ ] No design, drawing or part name changes when an old design is opened.
