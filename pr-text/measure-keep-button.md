# Measure: a Keep button on each result, and the kept measurements listed below

Branch: `claude/friendly-curie-murhmh`, code at `151afe03a5`

---

## Change

Measure gives a number once. After the next change you pick the same faces again to see whether the gap is still right.

Each result in the Measure window that a design can remember now has a **Keep** button. Below the results, **Kept** lists what the design keeps and measures it again after every change. Part of #39287.

This is the second of three steps and builds on #40771, which brought the saved record and the `measurement.*` commands. The labels in the view come next.

How it behaves:

- **Keep is on a pair's** distance, centre distance, closest and farthest distance and angle, and on each picked item's own diameter, radius, length, area or arc angle. One click keeps that value as `Distance 1`, `Diameter 1` and so on.
- **Where a design can't find a pick again, the button is off and says why:** points, sketch geometry, planes, axes, construction points, faces or edges of a mesh body, and the cut face of a section. Offsets, perimeters, the area inside several edges, slot sizes, second moments of area and positions are no kept values and have no button.
- **The list shows name, value in the design's units and state.** `About` stands before a number that was read off the display mesh, the same figures Measure itself marks as approximate.
- **No old numbers.** The list measures after the rebuild, beside the window's thread, and only while it is open. Until the answer is in, a row says `Updating`. `Not now` and `Lost` stand in place of a number, with the reason below the row.
- **A click on a row** lights the measured faces, edges and bodies in the view and offers the name to change and **Pick again**. What is left of a lost measurement stays picked, so only the missing face is picked anew. The cross deletes the measurement. Each of these runs the command of step one, so each is one undo step.
- **In a short window** the form rolls to the buttons of the row just clicked, and again after each new pick, as the results above them grow. The tables in Measure are now as high as their rows there and the form scrolls, where a table used to shrink to a row or two.

Decisions:

- **The list is in the Measure window only.** It belongs to the results it comes from, and a design with nothing kept shows nothing new but the buttons.
- **Default names instead of a question.** Keep is meant to be one click; the name can be changed in the list.
- **While a row is chosen, its faces are lit in place of the window's picks,** from the first frame after the click, so the two can't be mixed up. Another pick takes over again.
- **A measurement of a whole body** comes from the command. Measure picks no bodies, so the list says that it can't be picked again there.
- **The reasons under `Not now` and `Lost`** are the ones `measurement.list` gives. Those are in English for now, as in the list of review markups.
- **A cut face goes with its section,** so it can be measured but not kept. The button says so, and `measurement.add` refuses it with the same reason.
- **Materials and reflections set in the Render workspace stay valid** when a measurement is kept, deleted or undone, as it changes nothing a picture shows.
- **In the browser** the list is measured in the window's thread, since there is no other one there.

Three fixes to what #40771 brought, from the review of this pull request:

- **Several placements of a part at one place.** After Extract or a replacement by a link, a measurement of one of them stays with that one. It used to go to the first at that place, so a later move in the file was shown for the wrong placement.
- **A part moved within a linked design** is only followed when every placement was looked through. A search that stopped short could miss a second way to the part; now the measurement is lost instead of maybe wrong.
- **A measurement kept while a joint drag is shown** keeps its point on the part, where it used to be off by the drag.

`measurement.list` now also says of each item which face or edge it is now (`index`) and where (`at`), which the highlight needs. It stops between two measurements when the design changes meanwhile.

`docs/kept-measurements.md` describes the window.

Changes a default: no

Test change: two tests in `dialogs_dense.rs` that draw the results of Measure pass its picks as well, as the function they call now takes them for the Keep buttons. What they expect is unchanged.

## Validation

The test runs are on the code of commit `151afe03a5` (one check in an engine test has moved to compile time since), profile `ci`, with the app crates built without optimisation. The steps in the running app and the pictures are from `9dc37fd242`; nothing they show has changed since.

The design in the pictures: a 60 × 40 × 10 mm plate with a ⌀10 hole, a ⌀9.8 pin whose top is 5 mm above the plate, and a stop 0.3 mm beside it. Read from the list in the running app:

| Step | Expected | Shown in the list |
|---|---|---|
| Diameter of the pin, kept | 9.80 mm | 9.80 mm |
| Top of the pin to top of the plate, kept | 5.00 mm | 5.00 mm |
| Pin changed to ⌀9.6, 2 mm longer | 9.60 mm and 7.00 mm | 9.60 mm and 7.00 mm |
| Pin suppressed | no number, the reason | `Not now`, "the body `Pin` this face was on is made by `Pin`, which is suppressed" |
| Pin deleted | no number, the reason | `Lost`, "the body `Pin` this face was on no longer exists" |
| Picked again with the top of the stop for the pin | 0.30 mm | 0.30 mm |

The same steps ran at 800 × 560, with the side of the pin and the top of the plate: 0.10 mm, then 0.20 mm after the change to ⌀9.6.

New tests are in `markups_tests.rs`, `component_extract.rs`, `component_link_tree_tests.rs`, `measurement_ui_tests.rs` and `render_workspace_tests.rs`. The ones for the five points of the review fail without their fixes. They cover:

- each row's Keep saves the value it shows, for one item and for a pair, as one undo step;
- the button is off and says why for a point and for construction geometry, and sketch geometry and the faces of a mesh body are refused with their reason, as is the cut face of a section;
- one of several placements at one place keeps its measurement after Extract, a search that stopped short gives no way, and a point kept during a joint drag stays on the part;
- another row lights what it measures in the first frame after the click, and keeping a measurement leaves the reflections of the Render workspace valid;
- the list says `Updating` while it measures and never shows the old number; `Not now`, `Lost` and `About`;
- it measures only while it is open, stops when it is folded or Measure is closed, and measures a part where it shows;
- a row lights what it measures, renames, picks again and deletes, each as one undo step; a double-click on the cross deletes one row only;
- the items `measurement.list` gives back can be passed to `measurement.add`, and a list that is cancelled stops.

Test runs, by name filter:

| Crate and filter | Passed | Failed | Ignored |
|---|---|---|---|
| `solidcraft-engine`: `measurement cmd::markups measure component_extract cmd::component_link:: component_link_tree extract named_selection cut_face schema:: hostile_params_never` | 1205 | 0 | 9 |
| `solidcraft-ui-egui`: `measure control_job:: copy_read_audit render_workspace cut_face` | 691 | 0 | 5 |
| `solidcraft-ui-egui`: `i18n catalog icon readout tool_form refused ui_text pending report` | 843 | 0 | 1 |

Also clean: Clippy with warnings as errors, on all targets of `solidcraft-doc`, `solidcraft-engine`, `solidcraft-ui-intent`, `solidcraft-ui-kit` and `solidcraft-ui-egui`; the formatting; and the project's own checks of lists, layers, app geometry, mesh decisions, maths copies, raw files, assets, icons, UI containers, UI text, skills, translations, kernel cases and pending format changes. The browser build was checked at `9dc37fd242`, not again since; the list was not tried in a browser.

## Screenshots of the behavior (when observable)

Taken from the running app at 1280 × 720, unless it says otherwise.

Before, in version 0.72.0: the results have no Keep button, and nothing is listed below them.

![Before: Measure with two points picked, the results without a Keep button](images/measure-keep-00-before.png)

After: two faces kept, one row of the list clicked.

![After: Measure with the list Kept, one row picked and its two faces lit](images/measure-keep-07-chosen.png)

1. Measure is on the Inspect tab.

![The Inspect tab with the Measure button](images/measure-keep-01-inspect-tab.png)

2. The side of the pin is picked. Diameter, radius and area have a Keep button, the perimeter has none.

![Measure with the pin picked and a Keep button on its rows](images/measure-keep-02-pick.png)

3. Keep on the diameter.

![The message Kept as Diameter 1](images/measure-keep-03-kept-diameter.png)

4. Two faces: the top of the pin and the top of the plate.

![Measure with two faces picked](images/measure-keep-04-two-faces.png)

5. Keep on their distance.

![The results table with Keep on the distance and the message Kept as Distance 1](images/measure-keep-05-keep-distance.png)

6. Both are in the list below the results.

![The list Kept with Diameter 1 and Distance 1](images/measure-keep-06-list.png)

7. The second one renamed.

![The row now called Pin above plate](images/measure-keep-08-renamed.png)

8. The pin changed to ⌀9.6 and made 2 mm longer: the list shows the new values.

![The list with 9.60 mm and 7.00 mm](images/measure-keep-09-changed.png)

9. The pin suppressed.

![Both rows say Not now, with the reason](images/measure-keep-10-not-now.png)

10. The pin deleted.

![Both rows say Lost, with the reason](images/measure-keep-11-lost.png)

11. Pick again: the plate stayed picked, and the top of the stop takes the pin's place.

![The hint to pick two faces, and Use these picks](images/measure-keep-12-pick-again.png)

![The row has a value again, 0.30 mm](images/measure-keep-13-used.png)

12. A point can't be kept: the button is off and says why.

![Keep greyed out, with its tooltip](images/measure-keep-14-off.png)

In a small window, 800 × 560:

![Keep on the distance in a small window](images/measure-keep-15-small-keep.png)

![A row picked, its name and buttons in view](images/measure-keep-16-small-list.png)

![Both rows lost, with the reason](images/measure-keep-17-small-lost.png)

![Pick again after the second pick, Use these picks still in view](images/measure-keep-18-small-pick-again.png)

## Integration status

- Builds on #40771 at `d03f248955` with one small commit on top, `7349352df2`, which gives the reason why the cut face of a section can't be kept.
- Merged with `main` at `d0cf8a62cd`. A trial merge with `main` at `d587ee3f87` has no conflicts. It was not built or tested.
- #40717 (the leader of a circle in Measure) changes the same rows. Whichever lands second has conflicts in `dialogs_dense.rs` and `tool_form/readouts.rs`: the Keep buttons belong on the circle rows as well.
- The labels in the view follow in their own pull request.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
