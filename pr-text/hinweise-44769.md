# Review findings of 44769, for reading only

## 5100446835 crates/io/src/native_cad/design.rs:1670

** Trivial** · **Maintainability & Code Quality** · **Heavy lift**

**Move the face-comparison recipe to `solidcore-ops`.**

`farthest_apart` selects samples, sequences kernel sampling and distance queries, and reduces their results. This reusable geometry-comparison recipe now lives in the FreeCAD importer.

Expose the recipe through the kernel interface. Keep FreeCAD warning text and fallback decisions here. This keeps the comparison available to other geometry consumers without an IO dependency.

As per path instructions, code that “only sequences kernel calls” belongs in `solidcore/crates/solidcore-ops`. `.agents/skills/solidcraft-layers/SKILL.md:15` also assigns recipes that compare kernel results with tolerances to that layer.

_Source: Path instructions_

