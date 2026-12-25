# A pasted minus sign is refused in some fields

## What happens

Formulas accept both `-5 mm` and `−5 mm`, so most fields do. Some fields and files read the number on their own and accept only the keyboard hyphen. A value pasted from a standard, a data sheet or a web page often has the real minus sign `−` (U+2212), and then:

- the angle of a drawing view, the offset of a drawing dimension and the centre of a detail view are refused. Apply and OK are off, and the offset field gives no reason
- a whole number in a plugin's form is reported as outside its range
- weld points from a CSV file are skipped with "is not a number"
- `1e−3 mm` in a formula gives "unknown parameter `e`". If a parameter `e` exists, it is silently read as `1·e − 3`

Other fields take `−5 mm` but some controls stop working: arrow keys, the mouse wheel and the step arrows do nothing, and dragging the label does nothing. Clicking another sketch dimension while `−5 mm` is in the field puts that dimension's name into the text (`−5 mmd10`) instead of replacing it.

A dash `–` (U+2013), which word processors often put in place of a hyphen, is refused everywhere.

This has to land before negative numbers are shown with `−`.

## How to see it

Copy this sign: `−`

1. Make a drawing with a base view, edit the view and enter `−45` as the angle. The field is marked as wrong and OK is off. `-45` works.
2. Edit a drawing dimension and enter `−8 mm` as the offset. OK is off, with no message.
3. In Extrude, enter `−5 mm` as the distance, then press the up arrow key. Nothing happens. With `-5 mm` the value steps.
4. In Parameters, add `t` = `1e−3 mm`. It is refused.
5. In Parameters, add `t` = `–5 mm`, with the dash. It is refused.

`signs/beispiele/02-minus-eingabe.json` shows the formula part without the window.

## Expected

`-` and `−` mean the same wherever a number is read, typed or pasted, in the window, in formulas and in imported tables.

## Where in the code

Refuse or misread `−`:

| Place | Input |
|---|---|
| `crates/doc/src/expr.rs:568, 724, 967` | sign of an exponent |
| `crates/doc/src/expr.rs:675` (`ascii_form`) | knows the full-width `－`, not the small `﹣` |
| `crates/ui-egui/src/drawing_workspace/placement.rs:50` | drawing view, angle |
| `crates/ui-egui/src/drawing_workspace/panels.rs:835` | drawing dimension, offset |
| `crates/ui-egui/src/drawing_workspace/detail.rs:242` | detail view, centre |
| `crates/ui-egui/src/plugin_menu.rs:748, 879` | plugin forms |
| `crates/ui-egui/src/params_named.rs:1310`, `configurations_ui.rs:488`, `dialogs_assembly.rs:4214` | slider of a favourite parameter, unit in the configuration table, joint dynamics |
| `crates/doc/src/config_rules.rs:436` | value of a configuration rule: it loses its fixed unit, so changing the design's units changes the value |
| `crates/doc/src/weld_import.rs:195`, `crates/doc/src/params.rs:1175`, `crates/engine/src/generator/csv_table.rs:86`, `crates/io/src/point_cloud.rs:149`, `crates/io/src/airfoil.rs:240` | tables and text files |
| `crates/script/src/maths.rs:153` | `parse_int` and `parse_float` in scripts |
| `apps/solidcraft-cli/src`: `preview.rs:122`, `render.rs:99`, `lib.rs:2167` | command line values |
| `crates/doc/src/document.rs:6491`, `hole_reference.rs:245`, `assembly.rs:948, 973`, `project.rs:1353`, `project3d.rs:551` | stored coordinates that are read as plain numbers |

Controls that look at the text of a field themselves: `crates/ui-kit/src/fields.rs:395, 404, 435`, `crates/ui-egui/src/value_step.rs:302, 344`, `dim_view.rs:3021`, `length_input.rs:224`, `dialogs_assembly.rs:2056, 2080`, `dialogs_dense.rs:2065`.

## Proposal

1. Add `typed(text)` to `crates/display-units`: it turns the minus characters below into `-`.

   | Character | as a sign (at the start, after an operator, a bracket or a comma) | between two values |
   |---|---|---|
   | `-` `−` `﹣` `－` | minus | minus |
   | `–` `‐` `‑` | minus | refused, with a message that names the character |

   Between two values a dash usually means a range. Reading `10–20 mm` as `−10 mm` would give a wrong size without a word.
2. Use it at the places above and in the kit's `parse_number` (`fields.rs:186`), which already handles `−`. The formula reader applies the same rule to its tokens. Quoted text and names stay as typed.
3. The kit's value fields apply it to their text right after typing or pasting. The text of a field then always holds `-`, the seven controls above work without a change, and new designs store `-`, which older versions read everywhere.

Reading old designs does not change: `−` in a stored formula stays valid.

Changes a default: no

## Done when

- [ ] Each of the places above accepts `-5` and `−5` with the same result, with a test each in the existing test files.
- [ ] `1e−3 mm` equals `1e-3 mm`, also when a parameter `e` exists.
- [ ] `–5 mm` is read as −5 mm; `10–20 mm` is refused and the message names the dash.
- [ ] After pasting `−5 mm` into Extrude, the arrow keys, the wheel, the step arrows and dragging the label work.
- [ ] A design saved after pasting `−5 mm` stores `-5 mm`.
- [ ] Names, comments and quoted text keep the characters the user typed.
