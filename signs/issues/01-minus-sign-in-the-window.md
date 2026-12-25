# Negative numbers are shown with a hyphen instead of a minus sign

## What happens

Almost every negative number in the window is written with the keyboard hyphen `-`: `-25.00 mm`, `-45°`, `-12.5000 mm`. The hyphen is short and sits low, so in a dense table or beside a dimension it is easy to miss, and `10 -5` can read as a range. The proper sign is `−` (U+2212).

A few places already use it: the lower deviation of a drawing dimension, the rows of the draft analysis legend, axis names such as `−X` in the status line, and some help texts. So both signs appear side by side. In the draft analysis, the legend rows say `−5°` and the pull direction above them says `(-0.71, 0.00, 0.71)`.

Typing is a separate matter. `-` must keep working everywhere, see "A pasted minus sign is refused in some fields".

## How to see it

1. Run `signs/beispiele/01-minus-anzeige.json` and open the saved design, or build it by hand: a box left of and below the origin, and a user parameter `neg` = `-5 mm`.
2. Open Parameters. The Value column shows `-5.0000 mm`.
3. Pick a corner of the box and read the quick measurement: `-60.00 mm, -40.00 mm, -10.00 mm`.
4. Open Properties. The centre of mass has negative coordinates.
5. Start Extrude on a sketch and drag the arrow through the sketch plane. The field shows `-15.00 mm`.
6. Start a sketch and move the pointer to the left of the origin. The readout at the pointer shows a hyphen.

## Expected

Every negative number that a person reads in the window has `−`, in fields too. What is stored, exported, copied or sent to other programs keeps `-`.

## Where in the code

The full list with line numbers, triggers and severity is in `signs/bericht.md`, section 2: about 180 rows. Most come from a few helpers.

| Place | Role |
|---|---|
| `crates/ui-egui/src/prefs.rs:3040, 3060, 3075, 3084` (`show_mm`, `show_measure`, `show_mm_bare`) | about 60 callers, display only |
| `crates/ui-egui/src/params_dialog.rs:505` (`show_value`) | Parameters, display only |
| `crates/ui-egui/src/canvas.rs:1231-1251`, `crates/ui-egui/src/length_input.rs:135-194`, `crates/ui-egui/src/dialogs.rs:10442` | write the text of fields, which is stored later. Must keep `-` |
| `crates/doc/src/display_units.rs:40, 46` | feed fields as well as readouts. Must keep `-` |
| `crates/ui-kit/src/fields.rs:1504, 2095, 2734, 3293, 3336`, `crates/ui-kit/src/value_focus.rs:36, 86` | where fields that hold a value are drawn |
| `crates/ui-egui/src/i18n.rs:571` (`diagnostic`), `crates/ui-egui/src/lib.rs:7951` (`friendly_error`) | where engine messages enter the window |

Two existing patterns break if `−` is put into the text of a field: comparisons of the old text with the new (`value_focus.rs:62`, `fields.rs:2742`, `dim_view.rs:1711` and others), and guards that look for the text `"-0"` (`canvas.rs:1247`, `length_input.rs:145`). `params_dialog.rs:349` and `dialogs_motion.rs:716` even parse their own shown text.

## Proposal

1. **One shared place.** Add to `crates/display-units`, which any crate may use and none does today:
   - `Signed(f64)`, a `Display` wrapper that honours the precision, writes `−`, and writes no sign when the rounded value is zero. `format!("{v:.2} mm")` becomes `format!("{:.2} mm", Signed(v))`. This also ends `-0.00 mm`.
   - `shown(text)`, which turns a leading `-` before a digit into `−` in finished text. It leaves names, quoted text, threads such as `1/4-20` and ranges alone.
2. **Fields keep `-` and draw `−`.** The five kit fields draw `shown(text)` through `TextEdit::layouter`; the text itself does not change. One sign replaces one sign, so the cursor, the selection and undo stay as they are. Tried outside the repository with the vendored egui: text, cursor, selection and change flag were the same at every step. All fields in the list are covered this way, without edits to each dialog.
3. **Messages change at the window only.** Apply `shown` to the result of `diagnostic` and `friendly_error`, after the catalogs were matched. JSON, CLI and MCP replies keep their text.
4. **Readouts** use `Signed` directly.
5. **Copying keeps `-`**, because a spreadsheet reads `−5` as text. Fields copy their own text, so only `crates/ui-egui/src/quick_measure.rs:414` and `crates/ui-kit/src/layout.rs:1282` need the conversion back.
6. **A check that finds new places.** After each frame of a UI scenario (`crates/ui-egui/src/scenario.rs:343`), fail if a painted text would be changed by `shown`. `any_painted_text` (`crates/ui-kit/src/type_face.rs:199`) already gives every painted text. Names typed by the test need a short list of exceptions.

Not part of this: text that becomes geometry. `'STRIP' + k` in a sketch text builds the curves of the letters, so another sign would change saved parts. `crates/doc/src/text_params.rs:319` stays as it is.

Changes a default: no

## Done when

- [ ] Negative readouts, field values, axis labels and messages in the window show `−`.
- [ ] No readout shows `-0`, `-0.00 mm` or `−0.00 mm`.
- [ ] Typing, the cursor, selecting, undo and Apply behave as before in a field that shows `−5 mm`, and nothing changes when a field is only focused and left.
- [ ] A saved design, JSON replies, CSV and every exported file are the same as before, byte for byte.
- [ ] Copying a value gives `-5`.
- [ ] A UI scenario with a model on the negative side of the origin opens Measure, Properties, Parameters and the main dialogs, and the check on painted text passes.
