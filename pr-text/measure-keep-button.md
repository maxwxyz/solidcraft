# Measure: a Keep button on each result, and the kept measurements listed below

Branch: `claude/friendly-curie-murhmh`, code at `9dc37fd242`

---

## Change

Measure gives a number once. After the next change you pick the same faces again to see whether the gap is still right.

Each result in the Measure window that a design can remember now has a **Keep** button. Below the results, **Kept** lists what the design keeps and measures it again after every change. Part of #39287.

This is the second of three steps and builds on #40771, which brought the saved record and the `measurement.*` commands. The labels in the view come next.

How it behaves:

- **Keep is on a pair's** distance, centre distance, closest and farthest distance and angle, and on each picked item's own diameter, radius, length, area or arc angle. One click keeps that value as `Distance 1`, `Diameter 1` and so on.
- **Where a design can't find a pick again, the button is off and says why:** points, sketch geometry, planes, axes, construction points, and faces or edges of a mesh body. Offsets, perimeters, slot sizes, second moments of area and positions are no kept values and have no button.
- **The list shows name, value in the design's units and state.** `About` stands before a number that was read off the display mesh, the same figures Measure itself marks as approximate.
- **No old numbers.** The list measures after the rebuild, beside the window's thread, and only while it is open. Until the answer is in, a row says `Updating`. `Not now` and `Lost` stand in place of a number, with the reason below the row.
- **A click on a row** lights the measured faces, edges and bodies in the view and offers the name to change and **Pick again**. What is left of a lost measurement stays picked, so only the missing face is picked anew. The cross deletes the measurement. Each of these runs the command of step one, so each is one undo step.
- **In a short window** the form rolls to the buttons of the row just clicked, and again after each new pick, as the results above them grow. The tables in Measure are now as high as their rows there and the form scrolls, where a table used to shrink to a row or two.

Decisions:

- **The list is in the Measure window only.** It belongs to the results it comes from, and a design with nothing kept shows nothing new but the buttons.
- **Default names instead of a question.** Keep is meant to be one click; the name can be changed in the list.
- **While a row is chosen, its faces are lit in place of the window's picks,** so the two can't be mixed up. Another pick takes over again.
- **A measurement of a whole body** comes from the command. Measure picks no bodies, so the list says that it can't be picked again there.
- **The reasons under `Not now` and `Lost`** are the ones `measurement.list` gives. Those are in English for now, as in the list of review markups.
- **In the browser** the list is measured in the window's thread, since there is no other one there.

`measurement.list` now also says of each item which face or edge it is now (`index`) and where (`at`), which the highlight needs. It stops between two measurements when the design changes meanwhile.

`docs/kept-measurements.md` describes the window.

Changes a default: no

Test change: two tests in `dialogs_dense.rs` that draw the results of Measure pass its picks as well, as the function they call now takes them for the Keep buttons. What they expect is unchanged.

## Validation

All on commit `9dc37fd242`, profile `ci`, with the app crates built without optimisation, unless a row names another commit.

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

Nine new tests, three in `markups_tests.rs` and six in `measurement_ui_tests.rs`. They cover:

- each row's Keep saves the value it shows, for one item and for a pair, as one undo step;
- the button is off and says why for a point and for construction geometry, and sketch geometry and the faces of a mesh body are refused with their reason;
- the list says `Updating` while it measures and never shows the old number; `Not now`, `Lost` and `About`;
- it measures only while it is open, stops when it is folded or Measure is closed, and measures a part where it shows;
- a row lights what it measures, renames, picks again and deletes, each as one undo step; a double-click on the cross deletes one row only;
- the items `measurement.list` gives back can be passed to `measurement.add`, and a list that is cancelled stops.

Test runs, by name filter:

| Crate and filter | Passed | Failed | Ignored |
|---|---|---|---|
| `solidcraft-engine`: `measurement cmd::markups farthest component_extract cmd::component_link::tree`, on `7ead19c77c` | 150 | 0 | 0 |
| `solidcraft-engine`: `schema:: hostile_params_never`, on `7ead19c77c` | 417 | 0 | 0 |
| `solidcraft-ui-egui`: `measure control_job:: copy_read_audit` | 154 | 0 | 5 |
| `solidcraft-ui-egui`: `i18n catalog icon readout tool_form refused ui_text pending report` | 830 | 0 | 1 |
| `solidcraft-ui-kit` and `solidcraft-ui-intent`, all | 915 | 0 | 0 |

After `7ead19c77c` only `kept_measurements.rs` and `measurement_ui_tests.rs` in `solidcraft-ui-egui` changed.

Also clean: `cargo clippy --all-targets -- -D warnings` for `solidcraft-doc`, `solidcraft-engine`, `solidcraft-ui-intent`, `solidcraft-ui-kit` and `solidcraft-ui-egui`; `cargo fmt --check`; `scripts/test-format-pending.sh`; `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `skills`, `ui-containers`, `maths-copies`, `raw-files`, `ui-text-ids`, `assets`, `icons`, `i18n --check` and `kernel-cases --coverage`. `cargo check` of `solidcraft-web` for the browser passes; the list was not tried in a browser.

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

- Builds on #40771 at `a34cbd9e4f`, and with it on `main` at `dd5c945a08`.
- A trial merge with `main` at `ab8797ba40` has no conflicts. It was not built or tested.
- #40717 (the leader of a circle in Measure) changes the same rows. Whichever lands second has conflicts in `dialogs_dense.rs` and `tool_form/readouts.rs`: the Keep buttons belong on the circle rows as well.
- The labels in the view follow in their own pull request.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
