# Bot-Hinweise zu 44986, Kopf 0b6849ab0cadd6b48f778f6c0e50b8787b3393d0

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5106179042 crates/engine/src/cmd/annotation_arrange.rs:623

** Trivial** · **Maintainability & Code Quality** · **Quick win**

**Move the new coordinate calculations into `cad-geom`.**

This line computes a leader angle in the engine. The new module also computes projected distances at Line 203, a centroid at Line 363, and a midpoint at Line 478. Extract these calculations into the open maths layer. Keep annotation selection, grouping policy, and command handling here. This keeps the reusable layout maths testable without engine state.

As per path instructions, SolidCraft “holds state, selection, commands, settings, history and UI, and computes no geometry.”

## 5106179045 crates/engine/src/cmd/annotation_arrange.rs:780

** Minor** · **Functional Correctness** · **Quick win**

**Preserve each leader’s box index across views.**

A perspective view can show the annotation plane while its referenced feature is behind the camera. In that case, `figure` returns a box without a leader. The alternate orthographic projection can return both.

The combined result then has two boxes but only the second view’s leader. This enumeration assigns that leader `from: 0`, not `from: 1`. `layout::placed` consequently draws a synthetic leader between different views and uses it to score candidates. An isolated mapping check passes when both endpoints are visible and produces `(box view 0, endpoint view 1)` when the first endpoint is omitted.

Carry the source box index through the per-view concatenation instead of deriving it from the compacted leader list.

## 5106179049 crates/engine/src/cmd/annotation_arrange.rs:1023

** Minor** · **Functional Correctness** · **Quick win**

**Include pending placement state in the arrangement cache key.**

An uncaptured occurrence move can change the world bounds used by arrangement without changing either identity in this key. A cached preview can therefore supply placements for the previous part position.


Step by step




1. Run `annotation.arrange` with `dry_run: true` on a root-component plane.
2. Move a grounded occurrence with `capture: false`. This changes `pending_moves`, not the document. (crates/engine/src/cmd/component.rs:1969-1984)
3. World geometry now uses that pending move. Arrangement reads its bounds through `part_corners`. (crates/engine/src/lib.rs:4580-4599, crates/engine/src/cmd/annotation_arrange.rs:235-238)
4. **Repeat the same arrangement request and the old key still matches.** The cached annotations are returned or applied without recomputation. (crates/engine/src/cmd/annotation_arrange.rs:1023-1030)

**Expected** — Placement accounts for the current world geometry.

**From code** — The cache reuses placement computed before the move.





Include the placement inputs that affect `world_state`, or key the cache to the resolved world state.

## 5106179052 crates/engine/src/cmd/annotation_arrange.rs:1088

** Minor** · **Functional Correctness** · **Quick win**

**Reject a covered result before offering it as a free place.**

`places` uses a least-cost search, not a collision-free search. Overlaps have finite penalties, and the initial search accepts the best finite candidate even when every candidate overlaps. (solidcore/crates/cad-geom/src/label_layout.rs:328-352, solidcore/crates/cad-geom/src/label_layout.rs:543-545)

This return checks only viewport containment. For example, if the tool dialog covers the available drawable region, the helper can return `Some(at)` underneath that dialog. Existing annotations can likewise occupy every offered candidate.

Check the resulting box against the fixed annotations and `room.covered`. Return `None` when the result is not free, so callers can request manual placement.

## 5106179056 crates/ui-egui/src/model_arrange.rs:54

** Minor** · **Functional Correctness** · **Quick win**

**Arrange OK can apply a placement that was not previewed.**

If the document or model state changes after the preview finishes, the window keeps the old ready result for one dialog pass. The footer OK and corner OK still use the captured `valid` and `ok_enabled`, so a click in that pass sets `ok`. The apply step then runs `annotation.arrange` on the live document. The moved annotations land where the user did not preview them. One undo step reverses the change, but the preview-then-apply contract does not hold.

The Enter key already checks readiness after the window body runs. Apply the same check once before the apply step. This covers the footer OK, the corner OK, and Enter.


Step by step




1. The preview completes, and `ready()` returns true for `Some(Ok(_))`. (crates/ui-egui/src/model_arrange.rs:53-54)
2. The document or model state changes, so `is_now` returns false. (crates/ui-egui/src/model_arrange.rs:45-50)
3. **The dialog computes `valid` and `ok_enabled` from the stale result before the body runs.** (crates/ui-egui/src/dialogs.rs:9480, crates/ui-egui/src/dialogs.rs:9523)
4. The body calls `rows`, which clears `found` and starts a new worker. (crates/ui-egui/src/dialogs.rs:9641, crates/ui-egui/src/model_arrange.rs:145-148, crates/ui-egui/src/model_arrange.rs:63-65)
5. A footer OK or corner OK click sets `ok` with no readiness check. (crates/ui-egui/src/dialogs.rs:9694-9698, crates/ui-egui/src/dialogs.rs:9731-9735)
6. The apply step runs `Arrange::commands`, which sends `annotation.arrange` for the live document. (crates/ui-egui/src/dialogs.rs:9915, crates/ui-egui/src/model_gdt.rs:833, crates/ui-egui/src/model_arrange.rs:58-59)

**Expected** — OK applies only the arrangement the user previewed.

**From code** — The stale readiness value reaches the apply step through both OK buttons.

## 5106179058 crates/ui-egui/src/model_gdt.rs:642

** Minor** · **Functional Correctness** · **Quick win**

**Plane changes in the same frame can apply the previous plane's free place.**

When a new frame or datum feature has a free place, the search runs before the Plane choice updates `k.on`. If the user changes the plane and presses Enter in the same frame, `commands` pairs the old plane's location with the new plane. The annotation is then placed on the new plane at coordinates computed for the old one. Clear the cached free place when the plane changes, so Enter waits for a new search.


Step by step




1. The user opens a new frame or datum with a free place found on Front. (crates/ui-egui/src/model_gdt.rs:760-782)
2. In the next frame, `rows` runs `find_free` while `k.on` still points to Front. (crates/ui-egui/src/model_gdt.rs:642)
3. In the same frame, the user selects Top and presses Enter. The Plane choice sets `k.on` to Top. (crates/ui-egui/src/model_gdt.rs:660-664)
4. **Enter applies with the stale cache.** `offered` still returns Front's location, because it does not compare the cached plane. (crates/ui-egui/src/model_gdt.rs:214-216)
5. `commands` writes Front's `at` with Top's plane. (crates/ui-egui/src/model_gdt.rs:840-841, crates/ui-egui/src/model_gdt.rs:869-870)

**Expected** — The new frame uses a location searched for Top, or Enter waits until one is found.

**From code** — The new frame uses Front's cached location on Top.

## 5106179060 crates/ui-egui/src/model_gdt.rs:744

** Minor** · **Functional Correctness** · **Quick win**

**Pass a retained dialog rectangle to the free-place search.**

During the normal dialog body call, `app.viewport.dialog_rect` is `None`. The dialog clears it before drawing the body and assigns the new rectangle afterward (`crates/ui-egui/src/dialogs.rs:9319`, `crates/ui-egui/src/dialogs.rs:9641`, `crates/ui-egui/src/dialogs.rs:9721`).

Consequently, `covered` omits the dialog. The check on Line 755 also sees no dialog. Moving the dialog over an offered annotation can therefore leave the offered annotation hidden beneath it instead of finding another visible place.

Retain the previous completed dialog rectangle for both checks, or run the search after the dialog rectangle is available.

## 5106179063 solidcore/crates/cad-geom/src/label_layout.rs:511

** Minor** · **Performance & Scalability** · **Quick win**

**Bound joint-search work across the arrangement.**

Each unresolved pair can try four orders for every third label. The six-pass limit does not bound this inner work sufficiently for crowded layouts.

An isolated optimized-Rust probe of the reviewed search used `around` candidates, 30×7 label boxes, a 90×50 outline, a 100×60 visible field, gap 3, and the tests’ `spread` rule. With 64 labels, it made 16,982 joint-search attempts and took approximately 12 seconds. With 65 labels and the same 308 candidates per label, it made 2,507 attempts and took approximately 1.4 seconds because this branch was disabled.

Add a per-arrangement joint-search budget. Validate the budget with attempt counts, not timing assertions. Desktop previews run in a worker, but the web preview executes this search inline (`crates/ui-egui/src/model_arrange.rs:82-87`).
