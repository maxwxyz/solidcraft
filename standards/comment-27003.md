Three points that may help to decide the question here. I looked at how `main` works at `47d91ba1d8` and at how a standard could be chosen for a whole design (collecting issue: "Standards").

**1. Keep projection, line group and paper out of the number profile.**

A profile is copied into each drawing and can be replaced later with `drawing.set`. If it carried the projection, changing the number style of a finished drawing would also turn its views around. Two shops that both work to ISO can use different projections and line groups.

So I suggest:

- the **profile** holds what changes how a value is written or read: numbers, zeros, repeats, general tolerance, weld symbols, and the spacing of dimension lines (the comment above about 10 mm and 7 mm)
- the **template** holds what a new drawing starts with: paper, border, title block, projection, line group

Your "DIN / ISO metric" choice is then one template that names a profile. You pick one thing, and an existing drawing never turns its views.

**2. The general tolerance needs its edition.**

ISO 2768-1:1989 was replaced by [ISO 2768:2026](https://www.iso.org/standard/85741.html) on 9 November 2026, and ISO 2768-2:1989 by [ISO 22081:2021](https://www.iso.org/standard/72514.html). For welded constructions the current edition is ISO 13920:2023. (Source: [ISO open data](https://www.iso.org/open-data.html), read on 25 December 2026.)

Many drawings will name the 1989 edition for years. A built-in table should have the year in its id, for example `iso_2768_1_1989_m`, and a drawing should keep the edition it was made with. A table with only "ISO 2768" in its name would become ambiguous.

**The new edition isn't the old table with new numbers.** Its published scope covers linear and angular *sizes* only, for example a diameter or a width. Distances, such as a hole's position from an edge, are excluded. The 1989 edition covered linear and angular dimensions in general. So a profile with ISO 2768:2026 leaves the distances of a drawing without a general tolerance, and the drawing has to say so. I read the scope in ISO's open data, not the text of the standard, and I haven't compared the values.

**3. Weld symbols already hang on the profile, by its name.**

`drawn_convention` in [`weld.rs:40`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/drawing/weld.rs#L40) draws AWS symbols only if the profile's id is exactly `asme_y14_5`. A company copy of that profile, which this issue would make common, gets ISO 2553 symbols. A field in the profile fixes that. Details are in the issue "Drawings: centre lines, weld symbols and tolerances of one drawing can follow different standards".

**What would help from the maintainers:** is the split in point 1 right? If yes, the first two pull requests of this issue can start without waiting for the third.
