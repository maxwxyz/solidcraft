## Change

The Interference window listed every clash again at each check. Which ones are meant, which ones somebody still has to fix and which ones are new, you had to remember. Now you decide on a pair in the window, save the check, and the next check groups the list by what became of each pair.

This is the window for [keep decisions on clashes and show what changed since the last check](https://github.com/tangency-labs/solidcraft/issues/39281). The data and the commands are in [Keep decisions on clashes and say what changed](https://github.com/tangency-labs/solidcraft/pull/40765), which has to go in first.

Part of #39281.

Changes a default: no

Test change: the dropdown that chose a pair is gone, so the tests on it now click the row in the list, and "Mark intended" and "Why it is meant" are "Accept" and "Reason" there. The test that the dropdown still offers intended pairs beside a great many clashes is now one that every listed clash can be selected, because the list has no limit. No number changed.

**In a design without decisions** the list looks as before: Nearest, Interferes, and Near when a clearance is given. New is that a click on a row selects the pair.

**Deciding.** Select a row, type a short reason and press **Accept**, **To fix** or **Open**. Accept is the old **Mark intended** and saves the same thing; it needs a reason, the other two do not. Then the next pair without a decision is selected and scrolled into view, so a long list can be worked through from top to bottom. **Unmark** takes an accepted pair back, as before. When a new check no longer lists the selected pair, the reason typed for it is dropped, so it is never saved for another pair. A pair that was declared as meant for the session only says so, with the reason given there.

**The groups.** As soon as the design keeps a decision or a saved check, the list has the groups New, Changed, Open, To fix, Accepted, Fixed and Not checked, each with its number. Accepted is folded, and a group without pairs is not shown. A second line under the pair says what there is to know:

- Changed: "Moved by 5.00 mm", or the volume or gap it had before, and the old decision with its reason.
- Fixed: which parts the design no longer has, and what the overlap was.
- Not checked: why, for example a suppressed feature.
- To fix, Open and Accepted: the reason.

The line is cut off where the window is narrow. The full text is in the tooltip and, for the selected pair, under the list.

**Save check** is a button of its own and one undo step. It is there after a check of all bodies only. After a check of selected bodies the window says that a saved check needs all of them, because everything else would look unchecked next time. The next time the window starts with the clearance of the saved check, so that like is compared with like.

**Copy as CSV** gives the same table as before.

**Kit.** `Table` can put a line under a row (`note`), and the list builds only the rows that can be seen. No new kind of control was added, and all colours come from the theme.

### Left out

- The time and the name of a saved check. A design file holds neither today, and this is question 4 in [the pull request with the commands](https://github.com/tangency-labs/solidcraft/pull/40765).
- The texts "Mark intended", "Marked", "Why it is meant" and its example are no longer used here. I left their ids in the catalogue, because other changes still waiting in `assets/locales/pending/` carry them.

### Questions

1. **Should Accept, To fix and Open go on to the next undecided pair?** I suggest yes. With 50 clashes it saves 50 clicks. The pair just decided stays in the list, in its group.
2. **Should Accepted be folded from the start?** I suggest yes, as the issue asks for. The number in the heading still shows how many there are.

## Validation

All of this ran on Linux, at `24a284a11f`, the last commit that changes code, unless it says otherwise.

- The window's own tests (interference, clashes, intended pairs, results lists): 59 passed, 0 failed, 1 ignored. New ones check the groups and their order, a moved pair with its old decision, fixed and unchecked pairs with the reason, that the next pair is selected and scrolled into view, that a check of selected bodies cannot be saved, that the window starts with the saved clearance, and that every row of a list of 1,000 clashes can be selected.
- The wider window tests (dialogs, tool forms, tables, texts, audits): 1,654 passed, 0 failed, 3 ignored.
- That saving a check is one undo step is a test of the engine, at `366047e6cc`.
- `solidcraft-ui-kit`, the tests of tables: 55 passed, one of them new.
- Formatting, Clippy with `-D warnings` for the changed crates and for the engine and `solidcraft-doc` with all their tests, and `lists`, `i18n --check --no-registry`, `ui-text-ids`, `ui-containers`, `ui-modules`, `raw-files`, `layers`, `app-geometry`, `mesh-decisions`, `skills`, `assets`, `icons`, `licences` and `package-includes` of `cargo xtask`: passed.

After the review, with `main` at `19298d0f6b`, at `70567031a1`: the window's own tests, 61 passed, 0 failed, 1 ignored; the wider window tests, 1,707 passed, 0 failed, 3 ignored (with the same window code, before one test was made stricter); the tests of tables, 55 passed. Formatting, Clippy for the changed crates with all their tests and the same `cargo xtask` checks passed. New tests check that a reason typed for one pair is not saved for another, that the pair of a deleted body and the one of a new body with the same name can both be selected, that a pair meant for this session only is not listed as changed, that the line under the selected row is scrolled into view with it, and that the list does not jump when the accepted group is opened. Each failed with its fix switched off.

With `main` at `069d5361f8`, at `d19f98f367`: the window's own tests, 61 passed, 0 failed, 1 ignored. Two of them now check that the reason of a pair meant for this session is shown for the selected pair, and both failed before the fix. 46 more tests of the dialogs passed, with the one of `main` for picking a feature instead of a body. Formatting, Clippy for `solidcraft-ui-egui` with all its tests, and `lists`, `i18n --check --no-registry`, `ui-text-ids`, `ui-containers`, `ui-modules` and `raw-files` passed.

Time, in the running app on 4 cores with a software renderer and the window code built without optimisation: with 999 clashes listed, a frame takes 18 ms, and 7 ms without a list. Before only the visible rows were built it was 47 ms.

Not run: the whole test suite, `cargo xtask wasm` for this change, macOS and Windows. The translations were made by the tool that wrote this change, and no native speaker has read them.

## Screenshots of the behavior (when observable)

A housing with a bush, a key, a bracket, a dowel, a clip and a cover, made for this. All pictures are from the running app. "Before" is the app at `9ee6a94097`, which has the commands and the old window.

Before, at 1280 × 720 (`before-1-check`, `before-2-pair`, `before-3-marked`) and at 800 × 520 (`before-4-small`).

After, at 1280 × 720:

1. The first check, with nothing decided (`after-1-check`), and a pair selected (`after-2-pair`).
2. A reason typed (`after-3-reason`) and the pair accepted; the next one is selected (`after-4-accepted`).
3. The check saved, with decisions on several pairs (`after-5-saved`).
4. After changes to the design: the next check (`after-6-compared`), a moved key with its old decision (`after-7-changed`), a deleted dowel (`after-8-fixed`) and a suppressed clip (`after-9-not-checked`).

After, at 800 × 520 (`after-10-small`) and with all groups at 1600 × 1000 (`after-11-large`).

## Integration status

Built on `366047e6cc`, the state of [the pull request with the commands](https://github.com/tangency-labs/solidcraft/pull/40765) after its review. `main` at `069d5361f8` was merged in at `39ce61bc12`. The one conflict was in the check the window starts (`dialogs_assembly.rs`): `main` now finds the bodies of a picked feature, and this change asks for the review. Both are kept. I have not compared it with [the open pull request on the same window](https://github.com/tangency-labs/solidcraft/pull/39311) line by line, because I could not read it from here; a small conflict in `dialogs_assembly.rs` is likely.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
