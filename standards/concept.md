# One standard for a design: concept

State of the code: `main` at [`47d91ba1d8`](https://github.com/tangency-labs/solidcraft/tree/47d91ba1d84e0b78e2f288ce1e6621805e85f92a) (25 December 2026). The areas are listed in [areas.md](areas.md).

## Recommendation in short

1. **Show it first.** One window lists which standard applies to which part of the design and where that comes from. Nothing is saved and no result changes. This is useful without any later stage.
2. **Then one choice per design.** A design can name its standard: automatic, ISO, ASME, or a company's own. It fills in every area where nobody has chosen something else. It is saved in the design as a full copy, so the file reads the same on every computer.
3. **The program setting is only the start value for new designs.** It is never read again for a design that exists.
4. **Automatic stays the default.** Millimetres still give ISO and inches ASME. Files that say nothing stay automatic and don't change.
5. **Units, language, paper size and projection stay separate settings.** A company standard may suggest a paper size or a projection for new drawings. It never changes them on a drawing that exists.

## The options

| | A: one program setting | B: only templates | C: a standard saved in each design | D: everything separate, as today |
|---|---|---|---|---|
| New design is right from the start | yes | yes, with the right template | yes, from the program setting | no, up to five choices |
| Same file, another computer | can read differently | same | same | same, but scripts and the app create different drawings |
| Customer A wants ISO, customer B ASME | switch the program each time | two templates | two designs, each with its own | several choices per file |
| Changing a design later | unclear which files follow | templates act only once | one step with a preview | area by area |
| Company standard | each computer | one file per template | one entry, copied into each design | not possible for welds, projection and general tolerances together |
| What it needs | a preference | a design template (#21830), which doesn't exist yet | one field in the design format | nothing |
| Main risk | old files change | many copies that drift apart | users expect that it converts everything | wrong combinations stay unnoticed |

**Recommended: C, filled by A and B.** The program setting and the template only decide what a new design gets. After that the design is on its own. That is the rule for libraries too: a design holds everything it uses, and an update is an explicit step (#26314).

**What speaks against it.** "ISO" is not one set of rules. A single name can give the impression that the whole design conforms. And a switch can't convert the meaning of tolerances. For that reason the window always shows the areas with their editions, says what isn't supported, and names what needs attention. If the maintainers don't want a saved standard at all, stages 1 to 3 below still stand on their own.

## Three kinds of areas

A switch may treat these differently, and the window groups them this way.

| Kind | Examples | What a switch does |
|---|---|---|
| **Rules**: the same symbol or value means something else | tolerances on the model and on drawings, weld symbols and weld limits | shows what isn't valid in the other standard. Values are not rewritten, with one exception: welds are converted or the switch is refused, as `weld.standard` does today |
| **Look**: the same content is drawn differently | decimal mark, zeros, direction of dimension text, height of view labels, border zones, chain lines | redraws. Nothing typed by the user changes |
| **First choice**: what a tool offers for something new | fastener filter, sheet thickness list, thread series, hole sizes, template for a new drawing | changes only what is offered next. Nothing that exists changes, and the other standards stay in the list |

## Which choice wins

From strongest to weakest. The first one that says something wins.

| | Level | Saved where | Today |
|---|---|---|---|
| 1 | **One item**: the thread of a hole, system B of one weld symbol, the decimals of one dimension | in the item | exists |
| 2 | **Component** (model) or **drawing** (sheet) | in the design | exists: `annotation.standard`, `drawing.gdt.standard`, `drawing.set`, and `weld.standard` for all welds |
| 3 | **Design** | in the design | **new** |
| 4 | **Automatic**: from the units, for a drawing without a choice from its first sheet | not saved | exists |

The program setting and a template are not levels. They are read once, when a design or drawing is made, and write a choice at level 2 or 3. If the program setting is "Automatic", nothing is written.

A company policy acts on the program setting: recommended (start value) or mandatory (can't be changed). It doesn't rewrite files from customers or suppliers.

**Automatic or chosen.** Automatic means that nothing is saved. It is always the first entry of the list and always available again. The program never saves a value just because it was worked out. The one exception exists already: a drawing that has dimensions keeps the standard it reads in when its paper changes (`keep_standard`, #33961).

**The source is always shown**, in the same words everywhere:

| Text | Meaning |
|---|---|
| from units (mm) | automatic, by the design's units |
| from paper (A3) | automatic, by the first sheet |
| from the design | the design's standard |
| chosen here | set on this component, drawing or item |
| from the file | an imported file named it |
| fixed | SolidCraft has only this one |

## Assemblies and imported files

- The standard belongs to the component that carries the tolerance. A bought part with ASME tolerances stays ASME in an ISO assembly. The window lists only the components that differ from the design.
- When a design or a STEP file is inserted and it names its standard, the new component keeps it as its own choice. If the file doesn't name one, SolidCraft says so and uses the design's.
- One drawing reads by one standard. If it shows components with another one, that is reported. Nothing is converted.
- Weld symbols stay one standard for the whole design, as decided in #29347.

## Editions

- Each area saves the edition with its name, as `asme_y14_5_2018` or `iso2553_2019_a` do today. "ISO" alone is never saved as a rule.
- A new edition is a new value. It never replaces the old one in a file. The window says "A newer edition is available", and changing is a normal switch with a preview.
- This matters now: ISO 2768:2026 replaced ISO 2768-1:1989 on 9 November 2026, and a new edition of ISO 2553 is at the enquiry stage ([ISO open data](https://www.iso.org/open-data.html)).

## Company standard

1. A company copies ISO or ASME, changes single areas and gives it a name.
2. It is one entry in one library file, as #26314 plans for all libraries. Drafting profiles are the last step in that plan, and the standard can go with them.
3. A new design gets a full copy with the entry's id and revision.
4. If the library has a newer revision, the design says so. Update shows the differences first.
5. A managed computer can set it as the start value (#10260, #10648).

## Being honest about what is missing

- An area without support for the chosen standard says **"not available, stays ISO 5817"**, not nothing.
- JIS, GB and GOST appear greyed out with the reason and the issue. They can be chosen as a design's standard only when at least tolerances on the model and on drawings follow them.
- A value from a newer version of SolidCraft is shown by name and kept. It is never read as ISO or ASME.
- The window says "follows", never "conforms". SolidCraft supports a part of each standard.

## The window

No new title bar entry and no new mode. The Browser already has **Document Settings** with Units and Precision. It gets one more row, which opens a normal window made from the UI kit. Drawing Settings shows the same rows for its drawing. All windows below are drafts, not screenshots.

### 1280 × 720, stage 1: show only

```text
+-----------------------------------------------------------------------------------------+
|  title bar and toolbar: unchanged                                                       |
+----------------------+------------------------------------------------------------------+
| v Gear housing       |                                                                  |
|   v Document Setti.. |     +-- Standards ----------------------------------------- x -+ |
|       Units: in      |     | Automatic: ASME, from units (in)                         | |
|       Precision      |     |                                                          | |
|     > Standards: ASME|     | ! 1 thing doesn't match                                  | |
|       Parameters (4) |     |   Drawing 1 reads by ISO, the model by ASME.     [Show]  | |
|       Design Prop..  |     |                                                          | |
|   v Drawings         |     | RULES                                                    | |
|       Drawing 1    ! |     | Tolerances, model    ASME Y14.5-2018      from units (in)| |
|   > Bodies           |     |   Bearing cap        ISO 1101:2017        chosen here    | |
|                      |     | Weld symbols         ISO 2553:2019 A      chosen here    | |
|                      |     | Weld limits          ISO 5817             from symbols   | |
|                      |     |                                                          | |
|                      |     | DRAWING 1                                                | |
|                      |     | Tolerances           ISO 1101:2017        from paper (A3)| |
|                      |     | Numbers              ISO, decimal point   from paper (A3)| |
|                      |     | Weld symbols         ISO 2553:2019 A      from numbers   | |
|                      |     | Projection           Third angle          chosen here    | |
|                      |     |                                                          | |
|                      |     | FIRST CHOICE FOR NEW PARTS                               | |
|                      |     | Fasteners            Inch                 from units (in)| |
|                      |     | Sheet thickness      Gauge                from units (in)| |
|                      |     | Threads, holes       ISO metric           fixed          | |
|                      |     +----------------------------------------------------------+ |
+----------------------+------------------------------------------------------------------+
```

A click on a row opens the place where that value is set today: Drawing Settings, the tolerance panel or the weld panel.

### Later stage: choose and switch

The first row becomes a list. A choice opens the preview in the same window, nothing is changed yet.

```text
+-- Standards ------------------------------------------------------- x -+
| Standard   [ ASME                                                  v ] |
|            Automatic (ISO, from units)                                 |
|            ISO                                                         |
|            ASME                                                        |
|            Shop standard, revision 3               from library        |
|            JIS                                     not available yet   |
|                                                                        |
| ISO to ASME: what happens                                              |
|                                                                        |
| [x] Tolerances, model    7 tolerances, 2 need attention        [Show]  |
|       Symmetry is not available in ASME Y14.5-2018                     |
| [x] Drawing 1            redrawn, no value changes                     |
|       dimension text horizontal, view labels 6 mm, no trailing zeros   |
| [ ] Welds                stay ISO 2553:2019 A                          |
|       W3 has no symbol in AWS A2.4:2020                        [Show]  |
| [x] First choice         inch fasteners and gauges first               |
|                                                                        |
| Not changed: units, language, paper, projection                        |
|                                                                        |
|                                              [ Cancel ]  [ Change ]    |
+------------------------------------------------------------------------+
```

- An unticked area keeps its present value as its own choice ("chosen here").
- An area that can't be switched is unticked and says why. The others still can.
- **Change** is one undo step for everything.

### Small window (for example 800 × 600)

One column, the source under the value. The findings and the buttons stay in place, the list between them scrolls.

```text
+-- Standards ------------------- x -+
| Automatic: ASME, from units (in)   |
| ! 1 thing doesn't match    [Show]  |
|------------------------------------|
| RULES                              |
| Tolerances, model                  |
|   ASME Y14.5-2018                  |
|   from units (in)                  |
| Weld symbols                       |
|   ISO 2553:2019 A                  |
|   chosen here                      |
| DRAWING 1                          |
|   ...                            v |
+------------------------------------+
```

Every row is reachable with the keyboard. The state is written as text, not shown by colour alone.

