# Standards: one choice per design, and a clear answer to which standard applies where

### What are you trying to do

I want to say once that a design follows ISO or ASME, or my company's version of one of them. I want to see where that applies, and I don't want old files to change.

Today there are at least six separate answers in one design. They don't know about each other, and only some say where they come from:

| Area | Decided by, if nobody chose | Can be chosen for |
|---|---|---|
| Tolerances on the model | the design's units | a component |
| Tolerances on a drawing | the size of its first sheet | a drawing |
| Centre lines on a drawing | the size of the sheet they are on | nothing |
| Number style on a drawing | the drawing's standard | a drawing |
| Weld symbols on a drawing | the name of the number style | a drawing |
| Weld symbols and weld limits on the model | a personal setting | a design |
| Fasteners and sheet thickness offered first | the design's units | nothing |
| Holes, threads, sheet rule, frames, gears offered first | always metric | nothing |

**What goes wrong today:** an inch design has ASME tolerances on the model and ISO tolerances on its first drawing. A design set to AWS weld symbols can show ISO ones on its drawing. A company copy of the ASME number style loses its AWS weld symbols. Nothing tells the user.

### How you imagine it working

**1. See it.** A row **Standards** under Document Settings in the Browser opens a window that lists every area with its standard, its edition and the source: from units, from paper, from the design, chosen here, or fixed.

**2. Choose it.** The same window lets you set the design to Automatic, ISO, ASME or a company's entry. Before anything changes it shows what will be redrawn, what needs attention and what can't switch. One undo takes everything back.

**3. Start with it.** A preference, a template or a company policy decides what a new design starts with. After that the design is on its own, so a file reads the same on every computer.

```text
one item  >  component or drawing  >  design (new)  >  automatic, as today
```

**Rules for every part of this**

- **Automatic stays the default:** millimetres ISO, inches ASME. A file that says nothing stays automatic and doesn't change.
- **No value is converted by a switch.** The same tolerance symbol can mean something else in the other standard. Welds are the one exception, because `weld.standard` already converts throat and leg or refuses.
- **Units, language, paper size and projection stay separate.** A company can suggest them for new drawings.
- **Editions are saved.** "ISO" alone is never enough. ISO 2768 has a new edition since November 2026, and old drawings must keep theirs.
- **What is missing is shown:** "not available, stays ISO 5817". JIS, GB and GOST are listed as not available until their rules are checked.
- The window says "follows", never "conforms".
- No new title bar entry and no new mode.

The options that were compared, the windows for a large and a small screen, and the steps in detail: [concept](concept.md). All areas with their standards and code: [areas](areas.md).

### Steps

Each step is useful without the next one.

| | Step | Where | Can start | File format | Default changes |
|---|---|---|---|---|---|
| 1 | Show which standard applies where | **new-overview** | now | no | no |
| 2 | One drawing follows one rule | **new-drawing-one-rule**, #33763 | now, the weld part before the next release | drawing: one file | no |
| 3 | A new drawing takes the model's standard | **new-drawing-follows-design** | after a decision | no | **yes** |
| 4 | One standard for a design, with preview and one undo | **new-design-standard**, #36548 | after 1, better after 2 | design: one file | no |
| 5 | Tools offer sizes that fit an inch design | **new-inch-first-choice**, #6112 | after a decision | no | **yes** |
| 6 | Start value, settings profile, company policy | **new-program-default**, #10260, #10648 | after 4, the missing lock now | no | no |
| 7 | A company standard as one library entry | #26314, #27003 | after 4 and the library | uses 4 | no |
| 8 | JIS, GB, GOST, area by area | #36548, #24180, #20015 | each on its own | no | no |

Two more places where the choice changes a result, independent of the order:

- **new-weld-limits**: weld limits follow the symbol style, and unknown styles are judged by ISO 5817
- **new-ansi-sheets**: no template for ANSI sheets, and a tolerance note in millimetres and English on every new drawing

### Questions for the maintainers

1. **Is a saved standard per design what you want?** (step 4) Steps 1, 2 and 3 make sense either way.
2. **Should a new drawing follow the model instead of the paper?** (step 3)
3. **Should tools start with inch sizes in an inch design?** (step 5)
4. **Does the number profile stay a number profile**, with projection and line group on the template? (question in #27003)
5. **Should an area that can't switch stay behind, or stop the switch?** (step 4)

### Existing issues this builds on

- Tolerances on the model: #36548 with #39564, #18275
- Drawings: #27003 (one choice for metalwork drawings), #4896, #7257, #7258, #34866, #39648
- Welds: #24180, #29347, #33763
- Data: #26314, #10316, #27158, #24215, #32100, #34789
- Start values: #10523, #21830, #32695, #10260, #32279, #10648

### Smaller things found on the way

They don't need an issue of their own yet:

- `assembly.bom` always writes the mass in grams ([`bom.rs:97`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/cmd/bom.rs#L97)), while the parts list on a drawing has a unit of its own. An exported list for an inch design shows grams.
- Clearance holes come from two tables. For M16 the Hole tool gives 17.5 mm and a frame end plate 18 mm ([`features.rs:8542`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/cmd/features.rs#L8542), [`end_plate.rs:703`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/doc/src/end_plate.rs#L703)). That may be on purpose. If so, the end plate should say so.
- The drawing panel's list of standards turns every entry other than ISO into ASME ([`gdt.rs:955`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/drawing_workspace/gdt.rs#L955)). A third entry would silently set ASME (also noted in #36548).
- Surface texture has rules for ISO and ASME in the code, but no command uses them ([`surface_texture.rs:165`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/geom/src/surface_texture.rs#L165)). When it gets one, it should ask the design's standard (#7258, #36560).
- Welds of an inserted design don't come in (#36843). When they do, their standard has to be compared with the design's first, because a design has only one.
- The limits for weld angles name ISO 13920:1996 ([`weld_tolerance.rs:175`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/feature-weld/src/weld_tolerance.rs#L175)). The present edition is ISO 13920:2023. Whether the value used has changed needs someone with both texts.
- The aluminium grade is written "Aluminium" for fasteners and "Aluminum" for materials.

### How to check the whole

- [ ] A design saved by the last release, without any choice, opens and saves with the same standards in every area.
- [ ] One inch design, one millimetre design and one with a chosen standard show the same list on two computers with different preferences.
- [ ] The window, the command and the drawing agree about every area.

---

**Why a new collecting issue?** #27003 is the closest one. It is about drawings for metalwork and asks the maintainers one precise question. The tolerances on the model (#36548) and the welds (#24180) have their own plans. None of them covers how the areas fit together, and changing someone else's issue into this one would bury its question.

Checked by reading `main` at `47d91ba1d8` on 25 December 2026.
