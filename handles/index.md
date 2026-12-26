# Index: drafts for the handles of the 3D tools

Drafts only, nothing is posted. Status: 2026-12-26. Code read at `bbf3c1b300` of `main`, the tools of the eleven part issues and of #20225 checked in the web app 0.73.0 ([app-check.tsv](app-check.tsv), in German), issue and pull request texts from the copies on the branch `claude/brief-issues`.

## New issues, in this order

| Order | File | Target | Title | Why |
|--:|---|---|---|---|
| 1 | [main-issue.md](main-issue.md) | new issue, the list | Drag every size of a 3D tool in the model: which tool has a handle, which one still needs it | #33761 describes the shared handles, not the fields of each tool. About 20 tools with a useful value are in none of its cases. |
| 2 | [new-shell-dome-emboss.md](new-shell-dome-emboss.md) | new issue | Shell, Dome, Emboss and Bounding Solid: pull the main size with an arrow in the model | Often used, one arrow each, can start now |
| 3 | [new-hole-sizes.md](new-hole-sizes.md) | new issue | Hole: pull the diameter, the counterbore and the countersink in the model | Used daily, only the depth can be pulled |
| 4 | [new-pattern-angle-count.md](new-pattern-angle-count.md) | new issue | Patterns: turn the angle, slide the spacing and pull the number of copies in the model | Used daily. The angle can start now, the quantity needs an answer |
| 5 | [new-surface-distances.md](new-surface-distances.md) | new issue | Surface tools: pull thickness, offset, extension and angle in the model | Same small fix as in 2 |
| 6 | [new-fillet-chamfer-values.md](new-fillet-chamfer-values.md) | new issue | Fillet and Chamfer: one handle for each radius, both distances and the angle | Used daily, the simple case works already |
| 7 | [new-sheet-metal-handles.md](new-sheet-metal-handles.md) | new issue | Sheet metal: turn the bend angle and pull offset, gap and width in the model | Only Height and Hem Length can be pulled |
| 8 | [new-weldment-handles.md](new-weldment-handles.md) | new issue | Weldments: pull gussets, plates, caps, gaps and weld sizes in the model | Four of these tools are in no case of #33761 |
| 9 | [new-plastic-handles.md](new-plastic-handles.md) | new issue | Plastic tools: pull width, diameter, thickness and catch in the model | Only the height or length can be pulled |
| 10 | [new-sweep-pipe-thread.md](new-sweep-pipe-thread.md) | new issue | Sweep, Pipe and Thread: handles for twist, end scale, diameter and length | No handle at all today |
| 11 | [new-scale-handles.md](new-scale-handles.md) | new issue | Scale: pull a corner to change the factor | Waits for the square grip of #34576 |
| 12 | [new-extrude-remaining.md](new-extrude-remaining.md) | new issue | Extrude: handles for the offset of the start, the wall thickness and the taper on both sides | Waits for #34589 |

## Comments, after the issues

| Order | File | Target | What is new in it |
|--:|---|---|---|
| 13 | [comment-33761.md](comment-33761.md) | #33761 | Link to the list, which case has its details where, the tools that no case names, three questions |
| 14 | [comment-20225.md](comment-20225.md) | #20225 | Which of the five wishes are done, Parting Draft added, examples for checking |
| 15 | [comment-10647.md](comment-10647.md) | #10647 | Answers the open point of the first reply: which angles already have a turn handle |
| 16 | [comment-11985.md](comment-11985.md) | #11985 | The arrow already reacts to a double-click, one rule for all arrows |
| 17 | [comment-38924.md](comment-38924.md) | #38924 | Sizes of the other handles, larger area without larger arrows |

## Before posting

1. Post the list first, then 2 to 12. Then replace the file names in all texts with the new issue numbers, first in the list.
2. Upload the pictures from `images/` (PNG) and replace the paths. The SVG files are the sources.
3. Links to line numbers belong to `bbf3c1b300`. This is older than the latest `main`. Check each table "Today" once more before posting, above all Extrude, Move and joints.
4. The state of #34443 to #34985 changes fast. Check the sentences about waiting.
5. If nobody wants twelve new issues at once: 1 to 4 are enough to start. The others can follow when their step begins, the list then shows "planned" instead of a link.

## Search for duplicates

Searched in `issues/open-titles.tsv` (8,420 open issues and pull requests), once by tool name and once by the words arrow, handle, gizmo, manipulator, drag, grip and pull. Only titles were searched there. Full text was read where a copy exists.

| Topic | Found | Result |
|---|---|---|
| Shared handles | #33761, #34481 to #34985 | Own subject, comment 13 |
| Base shapes | #41195, #41203 | Fits, no new issue |
| Rib, Web | #36669, #36696 | Fits, no new issue |
| Plane at Angle, Tangent Plane, Point Along Path, Draft | #20225, #26900 | Fits, comment 14 |
| Offset Plane tilt | #18489, #18492 | Fits, no new issue |
| Move steps, step on or off | #37763, #31239 | Fits, nothing new to add |
| Align | #39481, #39559 | Fits, no new issue |
| Joint offsets | #28248, #28277, #34765 | Fits, no new issue |
| Exploded view | #28548, #33768 | Fits, no new issue |
| Capture Position | #40007 | Fits, no new issue |
| Stretch | #20512, #20540 | A tool of its own, only named as a neighbour in Scale |
| Dimensions of a finished feature | #33850 | Works without an open window, named in the list |
| Turning the arrow round | #11985 | Comment 16 |
| Size of the arrows | #38924 | Comment 17 |
| Angle handles in general | #10647, #2402 | Comment 15. #2402 is about the taper only and is solved by #34589 |
| Shell: direction of the arrow | #37089 is about previews | Nothing that fits, new issue 2 |
| Dome, Emboss, Bounding Solid | none | New issue 2 |
| Hole: diameter in the window | #4986 moves finished holes | Nothing that fits, new issue 3 |
| Pattern angle, quantity | #26900 is about planes in a pattern | Nothing that fits, new issue 4 |
| Thicken, Offset Surface, Extend, Ruled, Surface Extrude and Revolve | #24925 shows the normal direction and flips it, #35662 and #35663 are about negative distances | Nothing about pulling the value, new issue 5 |
| Variable fillet, two distances, chamfer angle | #27544 is about steps, #32457 about the side of the arrow | Nothing that fits, new issue 6 |
| Sheet metal | #5926 is about ways to enter the bend angle, #35958 and #37889 about ends | #5926 names a handle for the bend angle among other ways to enter it. It does not cover the other sizes. New issue 7 links it |
| Weldments | #36486 and #41168 look for the largest legs, #41172 is about the weld symbol | Nothing that fits, new issue 8 |
| Plastic | none | New issue 9 |
| Sweep, Pipe, Thread | #33748 is about start and end on the path | Nothing that fits, new issue 10 |
| Scale | #25979 is about a reference distance | Nothing that fits, new issue 11 |
| Extrude rest | #33465, #22918 | Other subjects, new issue 12 |

**Only the title was readable** for many of the neighbours, as the main repository is closed for this session. Before posting, read these once: #24925 (may already say something about Thicken), #5926, #35958 and #37889 (flange), #25979 (Scale), #33748 (Sweep), #27544 (steps in Fillet), #36486 and #41168 (Gusset), #4986 (Hole), #33768 and #39481.

Read in full: #1639, #2402, #10647, #11935, #11985, #18489, #18492, #20225, #20512, #22918, #26900, #28548, #29544, #31239, #32100, #33761, #33850, #34443 to #34985, #36669, #36696, #37763, #38924, #40007, #40922, #41195, #41203.

## Other files

- [inventory.md](inventory.md): all 187 commands with fields, handle of today with file and line, planned handle, benefit and effort.
- [app-check.tsv](app-check.tsv): 82 cases tried in the web app 0.73.0, in German. 78 fit the first version of the texts. The texts are corrected for the other four.
- `images/`: own sketches, clearly marked as drafts. The two files `today-*.png` are real screenshots of the web app 0.73.0.
