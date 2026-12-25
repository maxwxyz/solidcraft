# An empty box appears instead of the info symbol in the drawing panel

## What happens

Two texts in the drawing workspace start with the character `ⓘ` (U+24D8). None of the bundled fonts of the window contains it. Where the system has no other font with that character, an empty box is drawn instead. In the browser version this is the normal case, because the large fonts for Chinese, Japanese and Korean, which do contain it, are only loaded when such text appears.

On most Macs a system font fills the gap, so the symbol looks right there.

## How to see it

Best in the browser version:

1. Make a box and a drawing of it with a base view and a projected view.
2. Select the projected view and edit it. The note above "Bodies in this view" starts with an empty box, followed by "From the parent view".
3. Replace the text of a drawing dimension with your own. In the drawing panel's list of dimensions, the entry shows an empty box before "Overridden".

This follows from the character tables of the bundled fonts. It has not been checked in a running browser yet.

## Expected

An info icon, or no symbol at all, the same on every system.

## Where in the code

- `crates/ui-egui/src/drawing_workspace/panels.rs:365`
- `crates/ui-egui/src/drawing_workspace/panels.rs:1036`

`⌥` (U+2325) in the label `prefs.trackpad_zoom_modifier.alt` is not in the bundled fonts either. It matters on macOS only, where the system font has it.

## Proposal

Use the kit's icon for information in front of the text, or leave the symbol out: the notes are clear without it. Add a test that every character in the English catalog and in these labels is in a bundled font. `has_glyphs`, used in `crates/ui-egui/src/model_weld_symbols.rs:255`, answers that question already.

Changes a default: no

## Done when

- [ ] Both places show an icon or plain text in the browser version, with a screenshot.
- [ ] A test fails if a catalog text for a language that uses the bundled fonts has a character none of them contains, with `⌥` as a named exception.
