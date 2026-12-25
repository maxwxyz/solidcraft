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

**What speaks against it.** "ISO" is not one set of rules. A single name can give the impression that the whole design conforms. And a switch can't convert the meaning of tolerances. For that reason the window always shows the areas with their editions, says what isn't supported, and names what needs attention. If the maintainers don't want a saved standard at all, stages 1, 2, 3 and 5 below still stand on their own.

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
| 2 | **Component** (model) or **drawing** | in the design | exists: `annotation.standard`, `drawing.gdt.standard`, `drawing.set` |
| 3 | **Design** | in the design | **new** |
| 4 | **Automatic**: from the units, for a drawing without a choice from its first sheet | not saved | exists |

The program setting and a template are not levels. They are read once, when a design or drawing is made, and write a choice at level 2 or 3. If the program setting is "Automatic", nothing is written.

**Welds have no level 2.** A design has one weld standard (#29347), so a switch writes that field directly. It is the only area where a switch writes a value instead of leaving it to level 3.

A company policy acts on the program setting: recommended (start value) or mandatory (can't be changed). It doesn't rewrite files from customers or suppliers.

**Automatic or chosen.** Automatic means that nothing is saved. It is always the first entry of the list and always available again. The program doesn't save a value just because it was worked out. There are two exceptions, both to stop a drawing from changing its meaning unnoticed:

- A drawing that has dimensions keeps the standard it reads in when its paper changes. This exists (`keep_standard`, #33961).
- A new drawing saves the standard of its model when its paper alone would give another one (stage 3).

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
- This matters now: ISO 2768:2026 replaced ISO 2768-1:1989 on 9 November 2026. By its published scope it covers sizes only and leaves out distances, which the 1989 edition covered. A silent update would take the tolerance away from every distance. A new edition of ISO 2553 is at the enquiry stage ([ISO open data](https://www.iso.org/open-data.html)).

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

## Stages

Each stage is useful without the next one. The full text of each is in its draft.

| | Stage | Scope | Depends on | Saved | Commands | Default changes |
|---|---|---|---|---|---|---|
| 1 | [Overview](new-overview.md) | window and Browser row that show standard, edition and source, plus mismatches | nothing | nothing | `document.standards` (read) | no |
| 2 | [One rule per drawing](new-drawing-one-rule.md) | centre lines and weld symbols follow the drawing's or the design's choice | nothing. The weld part should come before the next release | drawing format: one file for the old line pattern, weld field in the number profile | `drawing.set`, `drawing.check` | no, old drawings keep their look |
| 3 | [New drawing follows the model](new-drawing-follows-design.md) | ISO or ASME of a new drawing comes from the model | a decision | `gdt_standard`, exists | `drawing.create` with `standard` and `source` | **yes**, inch designs |
| 4 | [One standard per design](new-design-standard.md) | saved choice, preview, one undo | 1, better after 2, #39564 | design format: `design-standard.rs` | `document.standards` with `standard`, `keep`, `dry_run` | no, Automatic stays |
| 5 | [First choice for inch designs](new-inch-first-choice.md) | hole, thread, plastic, sheet, later frame and gear | a decision, inch data for the last two | nothing new, a chosen series is written out | none, only what windows offer first | **yes**, inch designs |
| 6 | [Start value](new-program-default.md) | preference, settings profile, company policy | 4. The missing weld lock can be fixed now | preferences only | `file.new` with `standard` | no |
| 7 | Company standard | one library entry with a family, revision and update | 4, #26314 | the field from 4 | the library's commands | no |
| 8 | JIS, GB, GOST | area by area, each with checked rules | someone with the standards | new values only | none new | no |

Independent of the order: [weld limits](new-weld-limits.md) (design format: `weld-limits.rs`) and [ANSI sheets with the tolerance note](new-ansi-sheets.md).

### When a stage is done

| | Measured by |
|---|---|
| 1 | An inch design with one dimension and one default drawing gives exactly one finding, a millimetre design none. The saved file is the same byte for byte after opening the window. |
| 2 | ISO chosen on an ANSI B sheet gives ISO centre lines. A copy of the ASME number profile under another id still draws AWS weld symbols. Drawings from the last release look the same. |
| 3 | An inch design's first drawing reads by ASME on unchanged A3 paper. A millimetre design saves the same drawing as before. |
| 4 | A design without a choice saves the same bytes as before. `dry_run` names the same items as the switch. One undo restores tolerances, drawings and welds. The file reads the same on a computer with other preferences. |
| 5 | An inch design offers a Unified thread first. A millimetre design starts exactly as today. No saved feature changes. |
| 6 | Changing the preference changes no saved design. Every lock that Preferences asks for exists, and a test proves it. |
| 7 | A design made with revision 2 of a shop standard opens unchanged on a computer that has revision 3 or none, and says that there is a newer one. |
| 8 | An area lists a new family only when its rules were checked against the present edition by someone who has the text. |

### Why this order

Stage 1 costs no format change and no decision, and it makes the present mismatches visible. That gives the maintainers real cases for the questions behind stages 3 to 5. Stage 2 repairs rules that a central choice would otherwise carry along: if weld symbols still follow a profile's name, no switch can be right. JIS, GB and GOST come last because they need sources that nobody has checked yet, not because they matter less.
