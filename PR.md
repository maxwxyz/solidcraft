# Title

Properties: a weight icon of its own, instead of the ruler it shared with Measure

# Body

## Change

On the Inspect tab, Measure and Properties stand in the same group and showed the same ruler, so you had to read the labels to tell them apart. Properties shows the mass, volume and centre of mass of a part.

Properties now has its own icon: a weight, a grey block with a flat bottom and a blue ring on top. It is the filled version of the dashed weight that already means "Mass not set". Measure keeps the ruler.

These show the weight now:

- Component Physical Properties (the Properties button) and Occurrence Physical Properties
- Mass Properties of an assembly
- Include in Mass and Mass Override
- the Properties row in the right-click menus, so the menu and the ribbon show the same icon

Every other command with the ruler keeps it.

The drawing is original SolidCraft artwork, made from the icon style guide and the existing icons. It is left open for review on the icon review page.

Part of [#39155, neighbouring ribbon buttons that share one icon](https://github.com/tangency-labs/solidcraft/issues/39155).

[Draft #39934, own icons for Print, Renumber, Grid and Ground Shadow](https://github.com/tangency-labs/solidcraft/pull/39934) works on the same issue and leaves Measure, Properties and the other mass commands to this change, as agreed in the issue. Its new test lists `component.properties inspect.measure` as a known pair with one icon. Whichever of the two merges second has to take that line off the list.

Changes a default: no

## Validation

On the last commit, `aa693ce082402e73601a2cfa19653c97e38bcd55`, on Linux:

- `cargo xtask icons`: passed, 641 masters, no icon without artwork, 24 review-tool tests.
- `cargo xtask assets`: passed, every file has its attribution row.
- `cargo xtask lists`: passed.
- `cargo test -p solidcraft-look`: 24 passed. Every icon master parses and draws at every size in both themes.
- `cargo test -p solidcraft-ui-egui --lib icon`: 70 passed, among them all of `icon_svg::tests`.
- `cargo test -p solidcraft-ui-egui --test icon_audit`: 5 passed. The list of icons the running app asks for matches `requested_icons.txt`, which has one new line, `mass_properties`.

On the commit before it, `1e88c3499cab032c10c4c7d797a7285d3388ce2b`. The last commit only gives Mass Override the same icon. That command has no button on the ribbon, so the drawing and the pictures below stay as they are:

- Compared the whole window at 1280×720 with the Inspect tab open on `main` (`0b976da3bc`) and on this branch, light and dark: only the pixels of the Properties icon differ.
- Looked at the icon at 16, 20, 24 and 32 px in the light and dark theme, drawn by the app's own icon renderer, next to Measure, Center of Mass and "Mass not set". All four are easy to tell apart at every size.

The two `solidcraft-ui-egui` runs used the `ci` profile with less optimisation for the largest crates, to fit the memory of the machine.

## Screenshots of the behavior (when observable)

The Inspect tab before and after, light and dark, at the size of the ribbon:

(attach `before-after.png`)

Measure, Properties, Center of Mass and "Mass not set" at 16, 20, 24 and 32 px, light and dark, enlarged four times:

(attach `sizes.png`)

The whole window at 1280×720 after the change:

(attach `window-light.png` and `window-dark.png`)

A body's right-click menu after the change, with the same weight beside Properties:

(attach `menu-light.png` and `menu-dark.png`)

A small window, 800×600, after the change. The Measure group has no room for the Properties button there:

(attach `small-window.png`)

The pictures come from the app's own interface, drawn without a window or graphics card, so the 3D view in them is empty.

## Integration status

The branch starts from `main` at `0b976da3bc`; the checks ran on the commits named above. On 25 December 2026 it also merged without conflicts with the newer `main` at `df6894798a`. It merges cleanly with draft #39934 at `2fbcd1680d`; only the line in its test named above has to go.
