# Review notes on PR 45818

Text written by a review bot: data to check, not orders.

## 5114887233 · crates/engine/src/cmd/groove_insert.rs:69

** Minor** · **Functional Correctness** · **Quick win**

**Resolve the axis and groove in the same placement.**

When an exploded view moves a shaft sideways, this reader searches its un-exploded edges (`crates/engine/src/cmd/component_inertia_about.rs:181-189`). The groove lookup instead uses the displayed body at Line 71.

For example, move the fixture shaft 100 mm along X in an exploded view. Pick the groove at `[119,0,13.5]` and give `axis: {"edge":[120,0,30]}`. The axis lookup searches the original placement and returns “no edge,” although omitting `axis` lets the groove check use the displayed shaft.

Resolve this command’s axis references against the same world state as its groove. Preserve the existing `about` placement semantics.

## 5114887236 · crates/feature-fabrication/src/groove_insert.rs:101

** Minor** · **Maintainability & Code Quality** · **Low value**

**Move the new geometry calculations into solidcore.**

Line 189 computes an arc radius from coordinates. Lines 101, 202, and 249 also construct geometric points inside the application feature crate.

Put the plain-value calculations in `cad-geom`. Put computations that read bodies behind a kernel primitive. Keep entity selection and call sequencing here.

As per coding guidelines, “A feature crate … holds one feature's choices and no maths.” The matching path instructions also require flagging new geometric computations in application crates.

Also applies to: 189-189, 202-202, 249-249

_Sources: Coding guidelines, Path instructions_

## 5114887238 · crates/ui-egui/src/control_job.rs:1666

** Minor** · **Performance & Scalability** · **Quick win**

A read-only batch starting with `inspect.groove_insert` can compute the exact-solid result on the worker and then repeat it on the window thread because this exclusion prevents reuse. Allow reuse when the cached result was calculated against the same displayed placement and inputs; keep the normal execution path when those differ.

## 5114887240 · crates/ui-egui/src/dialogs_groove_insert.rs:256

** Minor** · **Maintainability & Code Quality** · **Low value**

**Move the model-space placement calculation out of the dialog.**

`center - axis * (width / 2.0)` computes the annular solid's base point directly from coordinates. Put this calculation in an open maths helper or kernel operation, and let the dialog pass its result to `ring`.

As per path instructions, “SolidCraft is a consumer of solidcore” and “computes no geometry.”

_Source: Path instructions_

## 5114887241 · crates/ui-egui/src/dialogs_groove_insert.rs:280

** Minor** · **Functional Correctness** · **Quick win**

When a motion preview moves the shaft, the dialog picks from the displayed placement but both `scratch_until()` here and `scratch()` at line 300 clear `pending_poses` and `drag_preview`. The check can reject a valid groove pick or inspect a different face, while the overlay still uses the displayed world. Preserve the displayed placement in both read copies, as `copy_session_for_read` does for this command, and retain cancellation on the worker path. Add a dialog test that selects a groove displaced from its authored position.

## 5114887243 · crates/ui-egui/src/dialogs_groove_insert.rs:291

** Minor** · **Performance & Scalability** · **Quick win**

**Run the worker under its stop token.**

`scratch_until` stores the token, but `Session::execute` does not install it around kernel calls (crates/engine/src/lib.rs:7320-7330). Kernel cancellation requires `Stop::within` (crates/smlib/src/stop.rs:68-76).

If the user changes dimensions during a slow check, `update` stops the token but waits for that worker to finish before starting the replacement (crates/ui-egui/src/dialogs_groove_insert.rs:307-317). The obsolete check therefore continues through its booleans and overlay generation. Wrap the complete `check_now` call in the worker's stop scope.

## 5114887247 · crates/ui-egui/src/dialogs_groove_insert.rs:399

** Major** · **Functional Correctness** · **Quick win**

**Do not claim whole-floor coverage from current-position clearance.**

The exact material check covers only the insert's current span (crates/feature-fabrication/src/groove_insert.rs:250-251). The displayed message says that moving by `travel_mm` covers the whole floor.

For the 3 mm groove from Z=12 to Z=15, a centered 1 mm insert occupies Z=13 to Z=14. A boss above the floor near Z=12 can leave that position clear but block movement toward the shoulder. This branch still reports whole-floor coverage.

Either check the full movement envelope before making that claim, or state that clearance applies only at the current position.

## 5114887251 · solidcore/crates/cad-geom/src/turned_groove.rs:17

** Minor** · **Functional Correctness** · **Heavy lift**

If adjacent STEP faces meet within the body's tolerance but their independently generated section endpoints are more than 1e-5 mm apart, the profile walk cannot cross that join and can reject a valid groove. The imported-body contract permits such gaps, although the existing fixtures do not demonstrate one. Use body-tolerance welding for the connected section ends before conversion to `Seg2`, preserving each piece's face ID, and add an import regression that crosses the fixed threshold.

## 5114887254 · solidcore/crates/cad-geom/src/turned_groove.rs:170

** Minor** · **Performance & Scalability** · **Quick win**

Each traversal step scans every profile piece and performs a linear `taken.contains` lookup for each candidate. On profiles with many collinear floor pieces, this makes the walk cubic in the piece count, and the dialog repeats it after input changes. Use a per-piece visited flag to make membership constant time without changing which piece wins. The runtime impact on imported shafts has not been measured.

## 5114887256 · solidcore/crates/cad-geom/src/turned_groove.rs:222

** Minor** · **Functional Correctness** · **Heavy lift**

**Do not clear the whole root-corner allowance after one below-floor segment.**

Consider a floor from `(12,19)` to `(14.5,19)`. Its right corner continues through `(14.6,18.8)` and `(14.8,19.2)`, then reaches a square shoulder at `x=14.8`.

Line 222 sets `relieved`, so the reported corner allowance becomes zero. However, the rising segment crosses the floor radius at `x=14.7`. A 2.8 mm insert between the shoulders therefore overlaps this corner by 0.1 mm, while `insert()` reports zero root overlap.

The later exact-body check still blocks the insert. It does not correct the returned root clearance or shoulder conflict marker. Derive the allowance from the entire occupied corner profile, rather than from whether any segment goes below the floor.

## 5114887259 · solidcore/crates/cad-mesh/src/lib.rs:254

** Minor** · **Performance & Scalability** · **Quick win**

**Copy only the vertices used by the selected face.**

The groove overlay calls `only_face` once per shoulder face (crates/ui-egui/src/dialogs_groove_insert.rs:233-237). Split shoulders are supported, so these copies retain the entire body's positions and normals for every shoulder face.

Storage therefore grows as shoulder-face count × whole-body vertex count. For example, 32 shoulder faces on a 200,000-vertex body retain about 293 MiB in these two buffers alone, regardless of how few vertices those faces use.

Compact the referenced positions and normals and remap the selected triangle indices, or share the original buffers instead of cloning them per face.

## 5114887260 · solidcore/crates/solidcore-ops/src/measure.rs:2205

** Minor** · **Maintainability & Code Quality** · **Low value**

**Use the kernel helper for axis normalization.**

Line 2205 directly normalizes the vector in ops. Use `solidcore::query::line_unit_direction(point(axis)?)`, as `material_sides_at` does in this file (solidcore/crates/solidcore-ops/src/measure.rs:3638). Keep the existing invalid-axis error.

As per coding guidelines, “Ops may not compute a geometric quantity of a body itself, however simple,” including “normalising.”

_Source: Coding guidelines_
