# Review remarks on #45740

Every remark was checked in the code first. Each test named here fails without its fix and passes with it, unless the line says otherwise.

## Answers

**5114330553** (`crates/doc/src/eval.rs`)
Fixed: a rename now follows into the faces of every later result that can take bodies in, also for a kept tool that the Combine names by its feature only; test `a_kept_tool_named_by_its_feature_takes_its_colour_along_when_renamed`.

**5114330557** (`crates/doc/src/history_names.rs`)
Fixed: for the copies of a Combine's tool, the exact names now come from the body the Combine found, the same one the face history was counted on, and the names a design saved stay as they are; test `copies_of_a_kept_tool_changed_since_keep_the_faces_it_had`.

**5114330565** (`crates/doc/src/history_names.rs`)
Fixed: a blend now takes the two faces beside its own edge, with their piece and copy, and only then puts them under their common keys; test `a_blend_on_one_of_two_copies_goes_with_the_faces_beside_it`.

**5114330569** (`crates/engine/src/cmd/component_clone.rs`)
Fixed: a component that was there before the copy keeps its own mark and what that mark covers, so a later Combine it left out stays left out; test `break_link_keeps_what_the_marks_cover_on_the_faces`, case "component".

**5114330573** (`crates/engine/src/cmd/component_extract.rs`)
Fixed: after Break Link the marks of the body, its component and the design cover the history that came in, as they covered the linked body whole; test `break_link_keeps_what_the_marks_cover_on_the_faces`, which compares the colour of every face before and after.

**5114330577** (`crates/engine/src/cmd/features.rs`)
Fixed: a pasted mark is translated to the ids of the pasted features, by the same function as the two remarks above; test `a_pasted_history_keeps_the_reach_of_its_mark`, with the Combine covered and left out, and with the originals deleted before the paste.

**5114330584** (`crates/engine/src/status_items.rs`)
Fixed: `component.set_color` and `component.cycle_color` do set the same colour as Identification Color on a component, so it now counts as a mark, also in an older design; test `a_component_s_own_colour_alone_leaves_the_rest_its_look`.

**5114330589** (`crates/ui-egui/src/identification_menu.rs`)
Fixed: after Select All in a large design the menu is for every shown body, in the view and on a Browser row; test `identification_color_is_offered_for_select_all_in_a_large_design`.

**5114330592** (`crates/ui-egui/src/identification_menu.rs`)
Fixed: a component that only the History bar still follows after a plain click on something else is no longer marked with it, and Ctrl+click still adds to it; test `identification_color_leaves_out_the_component_the_history_bar_still_follows`, with real clicks in both History layouts.

**5114330604** (`crates/ui-egui/src/lib.rs`)
Fixed: each view window now draws the More Colors card of its own menu; test `more_colors_opens_in_the_view_window_it_was_chosen_in`, with OK and Escape.

**5114330609** (`crates/ui-egui/src/viewport_appearance_tests.rs`)
Done: `unmarked_bodies_keep_their_look_beside_identification_colors` now compares the metallic, roughness and refraction values themselves. They were right before, so this test passes with and without the other fixes.

**5114330613** (`docs/book/src/guide/features.md`, `docs/book/src/reference/glossary.md`)
Done: both pages now say that a design without a single identification colour still shows the automatic component colours.

**5114330580, 5114330599** (one setting for each design)
Not changed: the choice is how a person wants to look at any model, like a visual style, so it is one choice for all designs on purpose, and the issue does not ask for one per design.

## Changed lines for the PR text

All of them are already in `pr-text/45740.md`.

- **Marking, Several objects at once**, new last sentence: "Select All in a large design works too."
- **Marking, More Colors…**, new last sentence: "It also works in a view window of its own."
- **Rationale**, in place of "It is remembered for every design and is not saved in one.": "It is one choice for all designs, remembered on this computer, and is not saved in a design."
- **Rationale**, in place of "Component Colors without any identification colour shows the automatic colours of all components, as before.": "As long as nothing has an identification colour, Component Colors shows the automatic colours of all components, as before. A colour set on a component alone counts as an identification colour, also in an older design."
- **Validation**, first table: four new rows, for a renamed kept tool, a tool changed after its Combine, a fillet on one of three copies, and Break Link and paste.
- **Validation**, second table: the numbers of this run, on `0b44d6def6`.

## Found beside it, not changed here

Custom Opacity has the same problem as More Colors had in a view window of its own. Steps are in `pr-text/issue-custom-opacity-view-window.md`.
