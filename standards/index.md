# Standards: files, targets and order

Research and drafts for one central choice of standard in SolidCraft. Nothing here is posted yet. Code state: `main` at `47d91ba1d8`, 25 December 2026.

**Read first:** [concept.md](concept.md) (recommendation, precedence, windows, stages) and [areas.md](areas.md) (every area with its standards, code and issue).

## New issues

Order is the suggested order of posting. The collecting issue comes first, so that the others can link to it.

| # | File | Title | Why it needs an issue of its own | Stage |
|---|---|---|---|---|
| 1 | [main-issue.md](main-issue.md) | Standards: one choice per design, and a clear answer to which standard applies where | No open issue covers how the areas fit together. Reason in the file | all |
| 2 | [new-overview.md](new-overview.md) | Show in one place which standard applies to which part of a design | Smallest useful step, no decision and no format change needed | 1 |
| 3 | [new-drawing-one-rule.md](new-drawing-one-rule.md) | Drawings: centre lines, weld symbols and tolerances of one drawing can follow different standards | Three rules in one drawing. The weld part is urgent, see below | 2 |
| 4 | [new-drawing-follows-design.md](new-drawing-follows-design.md) | Drawings: a new drawing of an inch design starts with ISO tolerances and ISO numbers | Changes the meaning of tolerances. Needs a decision | 3 |
| 5 | [new-design-standard.md](new-design-standard.md) | Choose one standard for a whole design, with a preview before anything changes | The core: saved field, precedence, switch. Needs a decision | 4 |
| 6 | [new-inch-first-choice.md](new-inch-first-choice.md) | Inch designs: holes, threads, sheet metal, plastic, frames and gears still start with metric sizes | #6112 covers thread pitches only. Needs a decision | 5 |
| 7 | [new-program-default.md](new-program-default.md) | Preferences: a start standard for new designs, also in settings profiles and company policy | #10260 and #10648 don't name these values. Contains a small bug: a lock that doesn't exist | 6 |
| 8 | [new-weld-limits.md](new-weld-limits.md) | Welds: the symbol standard also decides which acceptance limits are used | Changes what a check says. Not in #24180 | any |
| 9 | [new-ansi-sheets.md](new-ansi-sheets.md) | Drawings: templates for ANSI sheets, and a tolerance note that fits the drawing | #20015 and #21171 ask for the same for GOST only. Needs a decision for the note | any |

## Comments on existing issues

| # | File | Target | What is new there | When |
|---|---|---|---|---|
| 1 | [comment-33763.md](comment-33763.md) | #33763 | A copied ASME profile loses AWS symbols, and the design's weld standard isn't asked | **first**, before the next release saves these symbols |
| 2 | [comment-39648.md](comment-39648.md) | #39648 | The row "Standard" changes only the numbers, not the tolerances | soon, the pull request is open |
| 3 | [comment-27003.md](comment-27003.md) | #27003 | Suggestion for its open question (profile or template), editions of general tolerances | after the collecting issue |
| 4 | [comment-36553.md](comment-36553.md) | #36553 | Its open question about "Applies to": the 2026 edition excludes distances | any time |
| 5 | [comment-34866.md](comment-34866.md) | #34866 | ISO 2768:2026 replaced the edition the text names and covers less | any time |
| 6 | [comment-10316.md](comment-10316.md) | #10316 | Inch bolts are offered metric grades | any time |
| 7 | [comment-26314.md](comment-26314.md) | #26314 | Family of an entry, a company standard as one entry, `based_on` | after the collecting issue |

## Before posting

- Replace the names in bold (**new-overview** and so on) in `main-issue.md` by issue numbers, and "collecting issue" in the others by its number.
- The links to `concept.md` and `areas.md` in `main-issue.md` are relative. Make them absolute to a fixed commit of this branch, or remove them.
- The first line of each `new-*.md` and of `main-issue.md` is the title. The comment files have no title.
- Look at #33763, #39648 and #39564 again first. They were open when the copies were made, and may have changed.
- Check again that no newer issue covers one of the titles.

## Search for duplicates

Searched in the list of all open issues and pull requests (8,544 titles) on 25 December 2026, and in the full text of 90 issues that were copied for this work.

| Searched for | Titles found | Closest | Result |
|---|---|---|---|
| standard | 22 | #21885, #39564, #15651 | none about a choice for a design |
| ISO, ASME, ANSI, DIN, JIS, GB, GOST, EN | 28 | #27003, #20015, #21171, #34789 | single areas |
| inch, imperial, metric, UNC | 175 | #6112, #10316, #27158, #32100, #7407 | #6112 is the only one about a start value |
| policy, managed, company, settings profile | 13 | #10260, #10648, #32279 | none names a standard |
| template, title block | 24 | #10523, #21830, #22084 | none about ANSI sheets |
| weld | 70 | #24180, #29347, #33763 | none about limits separate from symbols |
| centre line, line width, line group | 36 | #27003 | none about paper deciding the pattern |
| tolerance, PMI, datum | 192 | #36548, #36550, #36553, #7257 | none about drawing and model differing |
| paper, sheet size, letter | 42 | #20015, #32695 | none about ANSI templates |
| retaining ring, O-ring, fold mark, wire gauge | 0 | none | listed in areas.md, no issue proposed |

**Limits:** closed issues and closed pull requests could not be searched. The hits were read by title, and the closest ones in full.

## What was checked and what wasn't

- **Code:** read at the commit above, every cited line was looked at. Nothing was changed. The app was not run.
- **Editions of standards:** number, year and status from the catalogues listed in areas.md. The texts of the standards were not read. Nothing here says that SolidCraft conforms to a standard.
- **iso.org** refuses automated requests (HTTP 403). The links to its pages were built from the ids in ISO's own open data file and were not opened. The links to code in the main project couldn't be opened from here either (the session has no access). Path and line were checked in a checkout of the same commit. All other links were opened.
- **Drafts of windows** are text sketches, not screenshots.
