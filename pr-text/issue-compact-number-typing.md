# Render: typing over a light's position can keep the old number's last digits

In the narrow number fields of the Render workspace, a click selects the whole number so that typing replaces it. When the number has more digits than the field shows, the last ones are not selected and stay behind what is typed.

**Steps**
1. Put a light at X = 10.123456 mm, for example with `render.lights.set`.
2. Render › Lighting: select the light and click its X position, which shows fewer digits.
3. Type `1.5` and press Enter.

**Expected:** 1.5 mm

**Actual:** 1.5456 mm. With X = 10 mm the same steps give 1.5 mm.

**Why:** `compact_number_field` in `crates/ui-kit/src/fields.rs` shows a rounded number until it has the keyboard and every digit from then on. The click selects as many characters as the rounded number had.

The numbers were measured in a test of the kit's field itself, with these values and a click, the text and Enter; not in the window with a light. Found while working on #45677, which doesn't use this field any more.
