<!-- Branch: claude/scale-parts-together -->
<!-- Title: Scale several parts at once as one, where they are shown -->

## Change

Scale can take bodies of several parts at once, about the design's origin, about the common centre of the bodies or about a typed point. The point was then read in each part's own coordinates, so with a part that had been moved every body was scaled about another place, and the parts moved apart or into each other. No message said so.

Now the bodies are scaled as one, where their parts are placed: one point for all of them, and each keeps its place to the others.

- **Origin**, also with no point given: the design's origin.
- **Centre**: the centre of the box round all the bodies as they are shown.
- **A typed point** (`origin`): the place as it is shown, in the design's coordinates. Before, it was that place only for the first body named. It is saved in the coordinates of that body's part and moves with it.

One body alone and bodies of one part give what they gave before.

Designs saved earlier keep their result. A Scale over several parts now saves `placed`, the mark #40476 and #40626 save with a picked point; without it a Scale is read as before, also when it is edited without choosing another point or other bodies (`crates/doc/src/format/pending/scale-parts-together.rs`).

Fixes #40872. Builds on #40626, which builds on #40476, #39692 and #39683.

Changes a default: no
