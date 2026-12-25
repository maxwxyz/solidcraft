# Proper signs everywhere: overview

SolidCraft shows `⌀` for diameters everywhere since #36516. The same is missing for the minus sign and some other signs. This issue holds the plan. The work is in the issues below.

## The rule

- **Shown:** the proper sign. `−` for minus, `×`, `±`, `°`, `·`, `≤`, `…`.
- **Typed:** anything reasonable. `-` stays the normal way to type a minus.
- **Stored, exported, copied, sent to programs:** `-`, as today. Older versions keep reading new designs.
- **The same in every language and drafting profile.** Unicode's locale data gives `−` for some languages and `-` for others. Following it would show German and Finnish users different signs for the same number. A drafting profile decides the decimal marker, zeros and `4X` or `4×`, not the minus.

## Issues, in this order

1. **A pasted minus sign is refused in some fields** (`02`). Comes first: once a field shows `−5`, people copy and retype it.
2. **Negative numbers are shown with a hyphen instead of a minus sign** (`01`). The shared formatter, the fields, the messages and the check.
3. **Drawing and sketch dimensions mix two minus signs** (`03`). Needs a maintainer's decision because of #15539.
4. **Texts use typed stand-ins such as "deg", "+/-" and "..."** (`04`).
5. **An empty box appears instead of the info symbol in the drawing panel** (`05`). Independent of the others.

## What stays `-`

Designs, JSON from the CLI, MCP and the control channel, STEP, IGES, DXF codes, SVG paths, G-code, CSV, scripts, names of faces, threads and standard parts, file names, hyphens in words, section letters such as `B-B`, and the length and pitch of a weld (`50-100`). Section 4 of the report lists the places.

## Decisions needed

1. May a negative dimension on a drawing in the default profile change from `-20.00` to `−20.00`? #15539 kept the hyphen on purpose.
2. Is a dash `–` accepted as a sign (`–5 mm`) and refused between two values (`10–20 mm`)?
3. Should formula fields write `45°` instead of `45 deg`? The text is stored in the design.
4. Text built from parameters, such as `'STRIP' + k`, becomes sketch geometry and part numbers. Proposal: leave the hyphen, because another sign would change saved parts.

## Found on the way, not part of this

- Measure shows the direction of a named plane or axis as a length: `Normal 0.00 mm, 0.00 mm, -1.00 mm`, and `-0.039 in` in an inch design (`crates/ui-egui/src/quick_measure.rs:286, 292`).
- Some rows always show mm, also in an inch design: `crates/ui-egui/src/snap_wake.rs:469`, `dialogs.rs:6177`, `dialogs_dense.rs:2637`, `dialogs_weld.rs:1617`.
- A message of the mid-surface tool prints `Vec3 { x: -10.0, y: 0.0, z: 5.0 }` (`crates/engine/src/cmd/surface.rs:1054`).
- Turning in a 3D sketch fills the angle field with 12 decimals (`crates/ui-egui/src/sketch_move_ui.rs:483`).
- `crates/display-units` is a copy of `crates/doc/src/display_units.rs` that no crate uses.
