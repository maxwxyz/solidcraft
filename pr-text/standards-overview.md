Title: Document Settings: a Standards window shows which standards a design and its drawings read by

## Change

A design can be read by different standards in different places, and SolidCraft doesn't say so. Tolerances on the model follow the design's units, a drawing follows the size of its first sheet, and a new weld follows a personal setting. So a new inch design has ASME tolerances on the model and ISO tolerances on its first drawing, because a new drawing starts on ISO A3 paper.

**Document Settings → Standards** in the Browser now opens a window that lists them, for everybody who sends a design or a drawing to somebody else:

- The design: tolerances on the model, weld symbols, and the weld limits that follow them. A component with a standard of its own has its own line.
- Each drawing: tolerances, number style, projection, and the weld symbols on it.
- Under each standard, where it comes from: set in the design or the drawing, or taken from the units, the paper size, the tolerances, the number style or the weld symbols.
- On top, what doesn't match: a drawing whose tolerances read by another standard than those on the model it draws, a drawing whose number style and tolerances differ, a drawing whose weld symbols differ from the design's welds.
- **Open Drawing** in a drawing's section opens it. The window stays open beside it and follows edits, undo and a switch to another design.

The window only shows things. It changes nothing in the design, makes no undo step and saves nothing new.

Scripts and agents get the same list from the new read-only command `document.standards`: `standards` with `area`, `value`, `edition`, `source` and the ids of the component, drawing or welds it applies to, and `findings` with `kind`, `drawing`, `value`, `against`, the components or weld symbols concerned, `why` and `fix` (the commands that make the two match). The window shows this reply and works nothing out itself.

The command and its reply types are new, so their shape is what to look at first. Some choices in it:

- The model and a drawing are compared only when the model has PMI (a dimension, a datum or a tolerance) in a component the drawing draws. Without any, nothing on the two can be read differently. Which components it draws is asked of each view's own filter, the one it is drawn with, so a part that every view hides or leaves out isn't compared. A view that keeps a configuration of its own is compared with the parts of that configuration, read from a copy of the design made as the view's own copy is. The other positions that a view draws over its own count too: a step of a motion study can switch the configuration, so an overlay can draw a part that the view's own position doesn't. Each such configuration is built once per reading, and only when nothing else already draws the component. That can take long on a large design, so the window reads beside itself and says so, and agents' calls run on a copy. A drawing with no view yet is compared with every component.
- A design with no weld standard has `value: null` and `source: preference`. The personal setting isn't in the design, so the command doesn't return it.
- A projection always has `source: chosen`, because every drawing saves one. The window says "Set in the drawing", since the drawing's template may have set it.
- The editions say which rules SolidCraft follows. Neither the window nor the command says that a design meets a standard.

Not in this PR, so the issue stays open:

- The standards offered first for new parts (fasteners, threads, sheet thickness). That choice is made in the UI only, and the command can't see it yet.
- A click that leads to where a value is set, for lines other than a drawing's. Several of them have no place of their own in the UI today.

Part of #40774

Changes a default: no

## Validation

The branch starts at `47d91ba1d8` on `main`. Everything below ran at `e2d20b3ec9`, the last code commit, unless it says otherwise.

- `cargo clippy -D warnings` for the engine crate with its tests: no warnings. The same for the UI crate at `c0a9268429`; it hasn't changed since.
- Engine: 1386 tests of the new command, schemas, annotations, drawing views and their pictures, configurations, drawing tolerances, weld symbols, the control channel and hostile parameters (`hostile_params_never_panic`) passed, 0 failed, 2 ignored.
- The new command has 9 tests in `crates/engine/src/cmd/standards_tests.rs`. They check the reply against its schema and that the design is the same before and after:
  - An inch design with a datum and an A3 drawing: ASME from the units, ISO from the paper, one finding. The same in millimetres: no finding. An inch design without PMI: no finding.
  - A component with its own standard is listed separately, and a view of one component is compared with that one only.
  - A component with ASME tolerances on an ISO drawing: one finding while the view draws it, none when its occurrence or its only body is hidden, when it isn't among the chosen ones, or when it is hidden in the Browser and the view follows that. At `fce85d4ddf`, hiding the occurrence or the body still gave a finding.
  - Three rows of a configuration table, one that suppresses that component's occurrence and one that suppresses the feature that makes its body: a view of each row is compared with that row's parts, whichever row the design is in. At `5f60fd1fc1` this test failed: a view of the row without the component still gave a finding.
  - Overlays that draw a step of a motion study which switches the configuration: a component that only an overlay draws is compared, one that the view's own filter leaves out isn't. At `c0a9268429` this test failed: the overlay gave no finding.
  - Weld symbols drawn by another system of ISO 2553, or by AWS, than the design's welds: the finding lists the symbols concerned, and doing what it says removes it.
  - Weld symbols and limits, with a weld that names the aluminium limits and with welds of two standards.
  - A number style that differs from the tolerances, and one of the shop's own.
- UI: 1285 library tests of the new window, Browser, control channel, drawing workspace and Design Properties passed, 0 failed, 8 ignored. At `c0a9268429`, a selection of 1447 with toolbar, translations, command search and keys passed too, 0 failed, 6 ignored. At `fce85d4ddf`: `icon_audit` 5 of 5, `window_widths` 4 of 4.
- The window has 5 tests: it shows the command's reply and follows an edit, an undo and **Open Drawing**; it names the edition each drawing saved, also when two number styles share a name; it follows what the Browser hides; it reads a view of another configuration beside itself, with the last list shown until the next is in; it fits 800×600 with five drawings. The Browser test for a second click on a Document Settings entry now covers this one too.
- `cargo xtask` `fmt --check`, `lists`, `ui-containers`, `ui-modules`, `layers`, `app-geometry`, `mesh-decisions`, `package-includes` and `skills` passed. `i18n --check` and `assets` passed at `c0a9268429`; no text or asset has changed since. At `fce85d4ddf`, `icons` and `kernel-cases --coverage` passed too.
- In the app on Linux (virtual display, software Vulkan), built at `fce85d4ddf`: the whole flow at 1280×720 and 800×600, in the dark and the light theme, in English, German, Japanese and Hebrew. With the keyboard, S, "standards" and Enter open the window and Esc closes it. Tab did not visibly reach **Open Drawing** within 90 presses; it goes through the title bar and the ribbon first, as it does with Design Properties open.

The UI crate and what it uses passed `cargo check` for `wasm32-unknown-unknown` at `c0a9268429`. The web build has no worker threads, so there the window reads in place, as the Properties card measures.

Not run: the full test suites, the web app itself, Windows and macOS. The screenshots are from `fce85d4ddf`.

## Screenshots of the behavior (when observable)

An inch box with datum A on its bottom face and a drawing on the default A3 sheet, 1280×720 unless it says otherwise.

1. The new row under Document Settings: `1-browser-row.png`
2. The window: the model reads by ASME, its drawing by ISO: `2-window-mismatch.png`
3. After **Open Drawing**: the window stays open beside the drawing: `3-drawing-open.png`
4. The drawing set to ASME (`drawing.gdt.standard`): the mismatch is gone, and the number style follows the tolerances: `4-drawing-asme.png`
5. Back in the model: `5-window-matches.png`
6. 800×600, with a weld standard and a second drawing: `6-small-window.png`
7. The same, scrolled to the end: `7-small-window-scrolled.png`

## Integration status

Built on `main` at `47d91ba1d8`. Later commits on `main` are not merged in yet.
