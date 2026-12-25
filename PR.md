# Title

Properties: a weight icon of its own, instead of the ruler it shared with Measure

# Body

## Change

On the Inspect tab, Measure and Properties stand in the same group and showed the same ruler, so you had to read the labels to tell them apart. Properties shows the mass, volume and centre of mass of a part.

Properties now has its own icon: a weight, a grey block with a flat bottom and a blue ring on top. It is the filled version of the dashed weight that already means "Mass not set". Measure keeps the ruler.

The weight is used wherever SolidCraft reports or sets what counts as mass:

- Component Physical Properties (the Properties button) and Occurrence Physical Properties
- Mass Properties of an assembly
- Include in Mass
- the Properties row in the right-click menus, so the menu and the ribbon show the same icon

All other commands with the ruler keep it. Mass Override keeps it too; it could take the weight in a later change.

The drawing is original SolidCraft artwork, made from the icon style guide and the existing icons. It is left open for review on the icon review page.

Part of [#39155, neighbouring ribbon buttons that share one icon](https://github.com/tangency-labs/solidcraft/issues/39155).

[Draft #39934, own icons for Print, Renumber, Grid and Ground Shadow](https://github.com/tangency-labs/solidcraft/pull/39934) works on the same issue and leaves Measure, Properties and the other mass commands to this change, as agreed in the issue. Its new test lists `component.properties inspect.measure` as a known pair with one icon. Whichever of the two merges second has to take that line off the list.

Changes a default: no

## Validation

All on commit `1e88c3499cab032c10c4c7d797a7285d3388ce2b`, on Linux:

- `cargo xtask icons`: passed, 641 masters, no icon without artwork, 24 review-tool tests.
- `cargo xtask assets`: passed, every file has its attribution row.
- `cargo xtask lists`: passed.
- `cargo test -p solidcraft-look`: 24 passed. Every icon master parses and draws at every size in both themes.
- Looked at the icon at 16, 20, 24 and 32 px in the light and dark theme, drawn by the app's own icon renderer, next to Measure, Center of Mass and "Mass not set". All four are easy to tell apart at every size.

Still running, to be added here before the PR is opened: `icon_svg::tests` and `icon_audit` of `solidcraft-ui-egui`, and the ribbon pictures before and after.

## Screenshots of the behavior (when observable)

The four icons at 16, 20, 24 and 32 px, light and dark, enlarged four times (`sizes.png`).

## Integration status

Checked against `main` at `0b976da3bc` on 25 December 2026: the branch sits directly on it, with no conflicts. It also merges cleanly with draft #39934 at `2fbcd1680d`; only the line in its test named above has to go.
