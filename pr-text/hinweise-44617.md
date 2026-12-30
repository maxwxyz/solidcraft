# Review findings on pull request 44617, head `09e2645363c174900cb0df409a696e619804f0d4`

The text below is the review bot's, unverified. Check each point in the code before changing anything.

## 5097877524, crates/doc/src/document.rs:9348

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Swap mark can be lost when an older release removes its last visibility setting.**

An older release can open a swapped design, then remove its last known visibility setting, for example by showing the last hidden body. That release then omits `visibility`, and the nested `swapped` field has no parent to return to. The save warns `Not kept: field `visibility`.`, and the reopened design loses the mark. The next swap then marks the normal view.

The fix must keep the mark when an older release saves it, and it must clear the mark when that release runs Show All. Do not move `swapped` to the top level as `hidden_sketch_copies` is kept. An older release's Show All would not clear a top-level mark, so the design would reopen as swapped with everything shown.

Until this is resolved, qualify the note in `crates/doc/src/format/pending/swapped-visibility.rs:3-5`. It should state that the last release keeps the mark only when that release still holds a visibility setting. Otherwise the mark is lost and a save warning is shown.

Step by step

1. An older release opens a design saved with `visibility.swapped = true`. The unknown nested field is kept. (crates/format/src/newer.rs:430-456)
2. The user edits the design in that older release so that it has no visibility setting it knows. (crates/doc/src/document.rs:9228-9229)
3. **The older release omits `visibility` on save, so the parent that holds `swapped` is absent.** (crates/format/src/newer.rs:728-755)
4. The restore names `visibility` as not kept and does not write the mark back. (crates/format/src/newer.rs:755)

**Expected**: The mark survives an older-release save that keeps the swapped view, and clears when that release runs Show All.

**From code**: The nested mark is lost when the parent record is omitted. A top-level mark would survive Show All in the older release.

## 5097877531, crates/engine/src/status_items.rs:294

** Minor** · **Functional Correctness** · **Heavy lift**

**Swap Shown and Hidden appears behind later analysis pills.**

`browser.swap_visibility` sets `visibility.swapped` but does not record when the swap became active. Each analysis activated after it is recorded first, so `status_items()` lists the analysis pill before the swap pill. For example, run `browser.swap_visibility`, then `inspect.zebra`. The Zebra item comes first, though the swap started first. This breaks the "Oldest active slot first" contract on `StatusItems.items` (crates/engine/src/status_items.rs:136).

Recording the swap in the swap and clear paths is not enough. Other paths also change `visibility.swapped`:

- The swap-back memory path returns early (crates/engine/src/cmd/browser.rs:1162-1171).
- Show All ends the swap (crates/engine/src/cmd/browser.rs:1642).
- Undo restores a swapped view (crates/engine/src/cmd/browser.rs:11097-11099).

If a swap ends without updating its record, its old position remains. A later swap cannot move that position, because `status_slot` leaves an id in place once it is listed (crates/engine/src/status_items.rs:360-361). The later swap can then sit behind a newer analysis again.

Update the swap's chronology whenever `visibility.swapped` changes. Record it at activation, and remove it when it ends. Keep the declared-order fallback for effects restored or assigned without command history (crates/engine/src/status_items.rs:295-296). Add tests that activate the swap and an analysis in both orders. Add tests that end and restart the swap through Show All and undo.

## 5097877538, crates/ui-egui/src/viewport_status.rs:25

** Minor** · **Maintainability & Code Quality** · **Quick win**

Changes a default: **The swap indicator changes for every user.**

Before this change, Swap Shown and Hidden shows a hatched viewport border. After this change, it shows a status pill instead. No setting retains the border. Issue `#44276` requests this replacement, but it is not purely additive.

Record the owner-approved exception described in `CONTRIBUTING.md:610`: `Changes a default: yes — , approved by the owner`, with the `owner-approved` label. The supplied description does not expose that declaration, so its current value is unknown.

As per path instructions, flag changes to “the UI's default layout or behaviour.” The coding guidelines also require identifying each changed UX default.
