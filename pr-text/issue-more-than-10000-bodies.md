<!-- Title: Physical Material also takes the body selected before when a component has more than 10,000 bodies -->

## What happens

A list of bodies in a command holds at most 10,000 names. In a design with more than that, two things go wrong in the window:

1. **Physical Material can include a body nobody asked for.** With two components picked in the Browser that have more than 10,000 bodies together, the menu's **Physical Material** can't select them. The message "Select: too many items" appears, and the window opens anyway, with the bodies of the components and the body that was selected before. OK would give that body the material too.
2. **Save As Mesh after Select All can't be saved.** The window opens with all bodies and asks for a file name. Only then is it refused: "`bodies` must list at most 10000 names". No file is written.

## Steps

1. A design with the body Pin and a component with one body, placed 10,051 times. A second, empty component.
2. For 1: select Pin, pick both components in the Browser, right-click one of them, **Component › Physical Material**. The window holds 10,052 bodies, Pin among them, where the menu entry stands for 10,051.
3. For 2: Select All, **Save As Mesh**, **Save**, choose a file.

## Expected

1. The window holds the bodies of the picked components only.
2. Either the file is written, or the refusal comes before the file name is asked for.

## Where

- `crates/ui-egui/src/context_menu_browser.rs`, `"ui.material"`: the result of `select.set` is ignored. `"ui.appearance"` is written the same way.
- `string_list` in `crates/engine/src/params.rs` sets the limit for the export commands. Without `bodies` they take the selection, so leaving the list out isn't a way around it.

Found with 0.78.0 while working on #45414, in tests that use the window's own menu and dialog code. That code is the same on main at `50711ff1fb`.
