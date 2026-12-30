# Review findings of 44443, for reading only

## 5099655163 assets/locales/pending/rebuild-as-timeline.json:1

** Minor** · **Maintainability & Code Quality** · **Low value**

**Add the required attribution row for this locale asset.**

Neither `ATTRIBUTION.md` nor `attribution/pending/` contains a row for this file. Add its author, source, and licence in a pending attribution file. The asset gate explicitly exempts pending locales, so passing that gate does not establish compliance.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset,” with new rows placed in `attribution/pending/.md`.

_Source: Coding guidelines_

## 5099655174 crates/engine/src/cmd/timeline_rebuild.rs:51

** Minor** · **Functional Correctness** · **Quick win**

**Declare both inspection commands read-only.**

`.noundo()` disables undo recording but leaves `effect` as `Effect::Edit` (`crates/engine/src/cmd/mod.rs:735-737`). The plugin catalog publishes that effect, and design listeners refuse non-read commands (`crates/engine/src/plugin.rs:1386`, `crates/engine/src/plugin.rs:1398-1404`). Thus, a listener cannot propose or check a timeline, although both commands leave the source design unchanged.

Add `.read_only()` to both specifications. Keep edit authority on `import.rebuild_timeline`.

Also applies to: 57-57

## 5099655181 crates/engine/src/cmd/timeline_rebuild.rs:115

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Unauthorized overwrite can replace a file created during the rebuild.**

The existence check at line 110 runs before the rebuild. The save at line 115 then replaces whatever is at `path` when it runs. If another writer creates that file during the rebuild, the caller's `overwrite` choice is not applied. The change should make the commit refuse an existing destination unless the caller passed `overwrite: true`. Passing `overwrite: false` to `file.save_as` does not fix this, because that flag only applies to the design's own file.

## 5099655192 crates/ui-egui/src/control_job.rs:170

** Minor** · **Data Integrity & Integration** · **Quick win**

**Preserve shown placements for file rebuilds too.**

This entry sends file rebuilds through `copy_session_for_read`, but its pose-preserving list includes only the two new inspection commands (crates/ui-egui/src/control_job.rs:499-525). `scratch()` clears `pending_poses` and `drag_preview` (crates/engine/src/lib.rs:8267-8275).

For example, preview a shaft translated perpendicular to its axis with `motion.play`, then supply its shown world-space axis. Inspection reads the translated shaft. An off-thread file rebuild instead reads the stored placement and refuses that same axis because no cylinder lies on it (crates/engine/src/cmd/timeline_rebuild.rs:266-307). Without an explicit axis, it can save the shaft at the old placement.

Include `import.rebuild_timeline` in the pose-preserving list so the off-thread preference does not change the result.

## 5099655199 crates/ui-egui/src/dialogs_rebuild_timeline.rs:232

** Minor** · **Functional Correctness** · **Quick win**

**Refresh dimension rows when the source changes.**

Change Parameters can remain open beside this dialog (`crates/ui-egui/src/params_dialog.rs:514-519`). If a source parameter changes the journal diameter from 8 mm to 10 mm, the body and axis parameters stay unchanged. A new comparison runs, but this condition retains the existing rows. The form still shows 8 mm as both the used and measured diameter. Because the untouched row sends no override, the engine uses the new 10 mm measurement (`crates/engine/src/cmd/timeline_rebuild.rs:319-324`).

Refresh measured and proposed values when the source changes. Preserve explicit edits and Keep selections by dimension ID.

## 5099655211 crates/ui-egui/src/dialogs_rebuild_timeline.rs:321

** Minor** · **Functional Correctness** · **Quick win**

**Preserve the prepared result when opening the tab fails.**

With 32 tabs open, `open_tab` refuses the new tab (`crates/ui-egui/src/documents.rs:2970-2979`). This line has already removed the prepared session. The form retains its matching check, and unchanged parameters prevent another read. Every later OK returns the wait message, even after tab space becomes available.

Check `tab_room` before taking the result. For other opening errors, restore the result or invalidate the cache so another read can run. Currently, the user must change an input or reopen the dialog.

## 5099655218 crates/ui-egui/src/lib.rs:2722

** Minor** · **Functional Correctness** · **Quick win**

**Run the host command check before rebuilding.**

If an embedding host installs a `CommandCheck` that refuses `import.rebuild_timeline`, this branch still rebuilds and opens a tab. `run_command` calls `rebuilt` directly, so it skips the check that normal command execution performs (crates/ui-egui/src/dialogs_rebuild_timeline.rs:339-343, crates/engine/src/lib.rs:7039). Schema validation in `prepared` does not invoke that check.

Call `Session::check_command` for the registered command before this direct execution. A refusal must return without opening a tab, as it does when `path` is supplied.

## 5099655228 solidcore/crates/cad-geom/src/turned_tests.rs:370

** Trivial** · **Maintainability & Code Quality** · **Quick win**

**Exercise facet centres and assert the expected deviation.**

With 24 mesh sides and 12 cuts, the first cut is at 15°, exactly on a polygon corner. The cuts do not pass through facet centres as the comment states.

A focused probe returned approximately zero deviation with 12 cuts. With 24 cuts, the first angle was 7.5° and the deviation was `0.051330831757` mm.

Use 24 cuts for the complete mesh. Assert that the deviation equals the expected sag within numerical tolerance. The current upper-bound-only assertion allows a regression that omits facet sag to pass.

As per path instructions, tests should “check values a wrong result would change.”

_Source: Path instructions_

## 5099655237 solidcore/crates/cad-geom/src/turned.rs:463

** Minor** · **Functional Correctness** · **Quick win**

**Keep a non-finite input rejected after subsequent values.**

`f64::min` and `f64::max` replace the NaN sentinel with the next finite value. A focused probe returned `Some([0.0, 1.0])` for `[NaN, 0.0, 1.0]`, but `None` when NaN came last.

The public `half_section` path also accepted a cylinder rim with a leading NaN point and returned no unresolved faces. Engine-generated rims are not shown to contain NaN, so this finding is limited to the public helper contract.

Use `try_fold` to return `None` immediately for any non-finite value. Add tests with the invalid point in different positions. As per coding guidelines, “NaN refuses.”

_Source: Coding guidelines_

