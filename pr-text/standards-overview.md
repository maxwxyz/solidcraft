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

Scripts and agents get the same list from the new read-only command `document.standards`: `standards` with `area`, `value`, `edition`, `source` and the ids of the component, drawing or welds it applies to, and `findings` with `kind`, `drawing`, `value`, `against`, `why` and `fix` (the commands that make the two match). The window shows this reply and works nothing out itself.

The command and its reply types are new, so their shape is what to look at first. Some choices in it:

- The model and a drawing are compared only when the model has PMI (a dimension, a datum or a tolerance) in a component the drawing draws. Without any, nothing on the two can be read differently.
- A design with no weld standard has `value: null` and `source: preference`. The personal setting isn't in the design, so the command doesn't return it.
- A projection always has `source: chosen`, because every drawing saves one. The window says "Set in the drawing", since the drawing's template may have set it.
- The editions say which rules SolidCraft follows. Neither the window nor the command says that a design meets a standard.

Not in this PR, so the issue stays open:

- The standards offered first for new parts (fasteners, threads, sheet thickness). That choice is made in the UI only, and the command can't see it yet.
- A click that leads to where a value is set, for lines other than a drawing's. Several of them have no place of their own in the UI today.

Part of #40774

Changes a default: no

## Validation

The branch starts at `47d91ba1d8` on `main`. The last code commit is `927a557a6a`. It differs from `fce85d4ddf`, which the UI tests and the app were built from, by one line break.

- `cargo clippy -D warnings` for the document, engine and UI crates with their tests, at `927a557a6a`: no warnings.
- Engine, built at `7afe227b23` (engine and document code are unchanged since): 512 tests of the new command, schemas, annotations, drawing tolerances, weld symbols and the control channel passed, 0 failed. 67 more passed, 0 failed, among them `hostile_params_never_panic`.
- The new command has 5 tests in `crates/engine/src/cmd/standards_tests.rs`. They check the reply against its schema and that the design is the same before and after:
  - An inch design with a datum and an A3 drawing: ASME from the units, ISO from the paper, one finding. The same in millimetres: no finding. An inch design without PMI: no finding.
  - A component with its own standard is listed separately, and a view of one component is compared with that one only.
  - Weld symbols and limits, with a weld that names the aluminium limits and with welds of two standards.
  - A number style that differs from the tolerances, one of the shop's own, and one this version can't read.
- UI, built at `fce85d4ddf`: 1387 library tests of the new window, Browser, toolbar, translations, control channel, drawing workspace, command search and keys passed, 0 failed, 4 ignored (measurements). `icon_audit` 5 of 5, `window_widths` 4 of 4.
- The window has 2 tests (it shows the command's reply and follows an edit, an undo and **Open Drawing**; it fits 800×600 with five drawings). The Browser test for a second click on a Document Settings entry now covers this one too.
- `cargo xtask` `fmt --check`, `lists`, `i18n --check`, `ui-containers`, `ui-modules`, `layers`, `app-geometry`, `mesh-decisions`, `assets`, `icons`, `package-includes`, `kernel-cases --coverage` and `skills` passed.
- In the app on Linux (virtual display, software Vulkan): the whole flow at 1280×720 and 800×600, in the dark and the light theme, in English, German, Japanese and Hebrew. With the keyboard, S, "standards" and Enter open the window and Esc closes it. Tab did not visibly reach **Open Drawing** within 90 presses; it goes through the title bar and the ribbon first, as it does with Design Properties open.

Not run: the full test suites, the wasm build, Windows and macOS.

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
