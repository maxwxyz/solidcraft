# Drawings: templates for ANSI sheets, and a tolerance note that fits the drawing

### What are you trying to do

I print on ANSI B (11 × 17 in). SolidCraft knows the ANSI paper sizes, but all ten built-in templates are ISO A4 to A0 ([`template.rs:42`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/template.rs#L42)). I have to change the paper of every new drawing or make my own template first.

The built-in templates also fill in a note about general tolerances ([`template.rs:61`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/template.rs#L61)):

> Unless stated: linear ±0.2 mm, angles ±0.5°. Break sharp edges 0.2 mm.

- It is in millimetres, also on an inch drawing.
- It is in English, whatever the drawing's language is.
- It is a promise about the part that nobody made on purpose. The number profile says "no general tolerance" at the same time ([`drafting_profile.rs:126`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drafting_profile.rs#L126)).

### How you imagine it working

**Templates**

- Built-in `ansi-b-part` and `ansi-c-assembly` first, the other sizes after that. Same title block, made for the sheet.
- They name no standard for tolerances or numbers. A template for paper shouldn't decide that.
- The border follows what SolidCraft can draw. It has only the ISO border style now ([`drawing_sheet.rs:446`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/geom/src/drawing_sheet.rs#L446)). A border with ASME zones is a separate step and needs a check against the standard.
- An inch design still starts on ISO A3 unless the user or a template chooses otherwise. A change of that default is a question for the maintainers.

**Tolerance note**

- The text comes from the drawing's general tolerance, in the drawing's language and units.
- If there is none, the cell is empty and the drawing check says "no general tolerance". It isn't filled with a number nobody chose.
- Existing drawings and saved templates keep their text.

### Question for the maintainers

The note in new drawings would change. **Should a new drawing start with an empty tolerance cell, or keep ±0.2 mm and convert it for inch drawings?** I recommend empty with a hint, because the value is a requirement for the shop. The pull request needs a line `Changes a default: …`.

### How to check

- [ ] `drawing.template.list` shows the ANSI templates, and `drawing.create` with `ansi-b-part` makes an 11 × 17 in sheet.
- [ ] PDF export of that sheet has the exact paper size.
- [ ] A new French drawing has no English tolerance note.
- [ ] An inch drawing never says "mm" in the note, unless someone typed it.
- [ ] Old drawings and templates look the same.

### Related

Part of the "Standards" collecting issue. #19884 and #22084 (language of the title block), #20015 and #21171 (the same for GOST), #27003 and #34866 (general tolerances), #3875.

Checked by reading `main` at `47d91ba1d8`.
