# FreeCAD import: only the shapes a file shows come in, and the window says how many it left out

## Change

A FreeCAD file keeps the shape after every step of a part, not only the finished one: two plates, the two joined, the joined part with rounded edges. FreeCAD shows the last one and hides the rest. When SolidCraft can't rebuild the steps of such a file, it brings in its finished shapes instead, and until now it brought in all of them on top of each other, the hidden ones too ([issue 26600](https://github.com/tangency-labs/solidcraft/issues/26600)).

Now only the shapes the file shows come in:

- **A file saved from the FreeCAD window** says for each object whether it is shown, and that is what counts. A shown object in a hidden part comes in and starts hidden. A hidden link's copy of a shown object starts hidden too.
- **A file saved without a window**, by a script for example, can't tell a part that was switched off from one that never had a window to be shown in. There a hidden shape is left out only when another shape of the file was made from it.
- When a file hides every shape, all of them come in, hidden.

**The window says it.** After you open or insert such a file, a message at the lower right says for example: "2 hidden shapes were left out. To bring them in, import the file again with Include hidden shapes." Nothing is said when no shape was left out. The text is translated.

**Include hidden shapes** is a new row in the import options of FreeCAD files, off by default. With it the hidden shapes come in too, and start hidden. For commands it is `include_hidden` on `doc.open` and `file.insert_step`. Their reply has the numbers in `hidden_left_out` (`shapes` and `objects`), beside the warning it already had.

**Reading a file twice.** The library that reads FreeCAD files, cadmpeg, no longer lists what a file says about its objects when it reads only the shapes (since version 0.7.13). Files saved from the window are still read once. A file saved without a window is read a second time for it when it has more than one shape, or when you ask for its hidden shapes and it places parts. If the second reading fails, all shapes come in and a warning says so.

Changes a default: no

## Validation

Run on Linux, with `main` at `2dd4bc2f60` merged in. The code is that of `8e9e92368d`; `2ee4bbf65b` after it only changes one window test:

- All tests of the crates that read the files: `solidcraft-cadmpeg` 94 passed, `solidcraft-io` 1654 passed and 8 ignored, plus its 31 integration tests.
- The FreeCAD, Rhino and Creo import tests of the engine (`native_cad_import.rs`): 22 passed.
- The window tests of opening files, import options and the History, 396 at `2ee4bbf65b`: pass, 4 ignored. Three of them are new: opening, inserting, and the option ticked or nothing hidden.
- Clippy with `-D warnings` on `solidcraft-cadmpeg` and `solidcraft-io` with their tests: pass. `cargo fmt --all --check`: pass.
- `cargo xtask lists`, `assets`, `layers`, `mesh-decisions`, `app-geometry` and `ui-containers` at `2ee4bbf65b`: pass.

| Case | Expected | Measured |
|---|---|---|
| two hidden blocks and a shown one, opened or inserted | 1 body, "2 hidden shapes were left out" | the same |
| the same with Include hidden shapes | 3 bodies, no note | the same |
| a file that hides nothing | 1 body, no note | the same |

Not run: the full test suites of the engine and the window, and `cargo xtask ci`.

## Screenshots of the behavior (when observable)

The file holds a bracket and the two plates it was made from. FreeCAD shows the bracket and hides the plates. All pictures are from the app at 1280×720.

1. Opening it asks for the options. **Include hidden shapes** is off.

![The options for opening a FreeCAD file, with Include hidden shapes off](images/40279-import-options.png)

2. Only the bracket comes in, and the message at the lower right says that 2 hidden shapes were left out and how to bring them in. Its last sentence was there before: it is about the steps that can't be rebuilt.

![The bracket, and the message that 2 hidden shapes were left out](images/40279-window-note.png)

3. The same file with **Include hidden shapes** ticked: three bodies, the two plates hidden, and nothing is said of hidden shapes.

![The browser lists three bodies, two of them hidden](images/40279-include-hidden.png)

## Integration status

`main` at `2dd4bc2f60` is merged in. Of the conflicts with `main`, those with the limit on the file size (`crates/cadmpeg/src/staged.rs`, `crates/io/src/native_cad.rs`, `crates/io/src/native_cad/convert/step_route.rs`) were resolved in the merge before that one: the limit and its error stay as they are on `main`, and the warning about hidden shapes left out stays as well. The last merge had no conflicts, but brought cadmpeg 0.7.13, which is why the second reading above is needed: at the merge commit `594313672a` alone, eight tests of this change fail, and `af573cd763` fixes them.
