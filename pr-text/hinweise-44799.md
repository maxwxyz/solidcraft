# Bot-Hinweise zu 44799, Kopf 25a61bee7a6e0e183430f6aad0e87f930f8d258e

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5106480076 crates/engine/src/cmd/surface_analysis.rs:1945

** Minor** · **Functional Correctness** · **Heavy lift**

**Unreadable seams between bodies appear as Open warnings.**

When two surface bodies' open edges meet but no station is readable, the edges are not shown as **Not measured**. Each edge's whole length is reported as an open piece with a warning. The summary also counts these edges as open. The unavailable-derivative case is lost on this path.

Report unreadable between-body seams as **Not measured**, without a warning or verdict. Count them apart from open edges. The kernel report must carry the affected edges, not only a count, so the engine can create those rows. The `SheetSeams::open` contract (solidcore/crates/solidcore-ops/src/continuity.rs:498-500) currently includes unmeasured edges, so that contract must change with the engine.


Step by step




1. The user runs `between` on two surface bodies. Their open edges meet, but no station on the seam is readable. (solidcore/crates/solidcore-kernel/src/query/continuity.rs:762-774)
2. The producer records the pair as unmeasured and does not cover its edges. (solidcore/crates/solidcore-ops/src/continuity.rs:720-726)
3. **The open pass still emits each edge, because `met` is set and nothing covers it.** (solidcore/crates/solidcore-ops/src/continuity.rs:740-766)
4. The kernel passes those pieces through as `open` with only an unmeasured count. (crates/kernel-solidcore/src/continuity.rs:251-262)
5. The engine stores them as `ContinuityOpen` rows. (crates/engine/src/cmd/surface_analysis.rs:1943-1959)
6. The UI shows them with `warning: true`. (crates/ui-egui/src/viewport_details.rs:430-438)

**Expected** — The edge appears as "Not measured" with no warning, as single-body edges do. (crates/ui-egui/src/viewport_details.rs:440-449)

**From code** — The edge appears as an open warning. The unmeasured count shows it only in the summary.

## 5106480083 crates/engine/src/cmd/surface_analysis.rs:1964

** Minor** · **Functional Correctness** · **Quick win**

**Preserve disjoint edge selections when `add` is true.**

Measure one edge pair of bodies A/B, then measure a different edge pair of A/B with `add: true`. These filters delete the first result because `same_bodies` compares only body names. This contradicts the command help, which promises to retain seams except those measured again.

Include the searched edges in the replacement scope. Keep replacement of seams and open pieces together when the same search runs again with a different distance.

## 5106480086 crates/kernel-solidcore/src/continuity.rs:101

** Minor** · **Functional Correctness** · **Quick win**

**Build curve candidates only for point picks.**

An index-only request now reads every visible edge’s exact curve before validating the index. A held body can provide valid topology and tangents without providing an exact curve (`crates/kernel-api/src/held.rs:215-219`). In that case, `edge_exact` requests the body’s record (`crates/kernel-solidcore/src/body.rs:1928-1934`). If that export fails, the enclosing `brep_query` rejects the otherwise valid index pick (`crates/kernel-solidcore/src/body.rs:3863-3868`).

Previously, the same index pick needed only topology and succeeded. Initialize `curves` lazily when the first `EdgePick::Point` is encountered. This also avoids copying unrelated spline curves for index-only requests.

## 5106480091 crates/ui-egui/src/sketch_tools.rs:333

** Minor** · **Functional Correctness** · **Quick win**

**Seam row clicks can draw two labels at one place.**

After two bodies are measured with the Continuity tool active, the saved worst-place labels stay on screen. Clicking a seam row adds the row's limiting-place label at the same point. When both labels mark the same worst measurement, they overlap. Show one label for each place. Remove the saved label at the located point, or do not draw the located label while the saved labels are shown. Choose one label text for that place.


Step by step




1. The user measures two bodies with the Continuity tool active. The reply pins one label per seam at its worst place. (crates/ui-egui/src/sketch_tools.rs:847-856, crates/ui-egui/src/sketch_tools.rs:871-890)
2. The user clicks that seam's row. The handler sets `located_record`, runs `view.apply`, and runs `select.set`. It does not clear the saved labels. (crates/ui-egui/src/viewport_details.rs:850-861)
3. **Both labels draw at the same place.** `marks()` draws the located label first, then the saved labels while the tool is active. (crates/ui-egui/src/sketch_tools.rs:331-343, crates/ui-egui/src/viewport_details.rs:541-545)

**Expected** — One label marks the place.

**From code** — The located label and the saved label are both drawn at the same worst-place point, with different text.

## 5106480098 crates/ui-kit/src/details.rs:117

** Major** · **Functional Correctness** · **Quick win**

**Update the gallery literals for both new fields.**

`apps/ui-kit-gallery/src/pages/layout.rs:198-199` still constructs `DetailFinding` without `tip` or `selected`. Both literals now fail with missing-field errors. The gallery is a workspace member, and CI runs `cargo check --workspace --all-targets --locked` (`.github/workflows/ci.yml:1104`).

Add `tip: None` and `selected: false` to both literals.





Also applies to: 122-122

## 5106480105 crates/ui-kit/src/details.rs:218

** Minor** · **Functional Correctness** · **Quick win**

**Use a formatter that preserves the requested precision.**

`places_for` can request twelve decimal places, but `bounded_length_field` delegates to `length_number`, which caps precision at eight (`crates/doc/src/display_units.rs:32-44`).

A standalone Rust probe confirmed that a gap of `0.000001 mm` requests nine decimal places in metres but displays as `0.00000000 m`. The same gap displays correctly in millimetres. The stored limit remains nonzero.

Give `SmallLength` a formatter that supports its calculated precision, with scientific notation when needed. Keep the existing `Length` display policy unchanged.

## 5106480112 solidcore/crates/solidcore-kernel/src/curve/proximity.rs:2361

** Minor** · **Functional Correctness** · **Heavy lift**

**Preserve the shared-edge query’s whole-edge tolerance contract.**

Consider a free line edge from 0 to 10 and a shared line edge from 0 to 9.999, with radius 0.01. Previously, `certified_overlap` proved the whole free edge within that radius. This filter now removes its endpoint and truncates the run to 9.999.

The unchanged consumer requires exact whole-edge run coverage at `solidcore/crates/solidcore-kernel/src/query/shared_edges.rs:185-191`. It therefore omits this edge, although every point remains within the documented distance.

Keep the shorter run for continuity analysis, but update the shared-edge consumer to prove full-edge proximity. Add a regression test with this tolerated overhang.

## 5106480118 solidcore/crates/solidcore-ops/src/continuity.rs:879

** Minor** · **Functional Correctness** · **Quick win**

**Equal run ends make open-gap reporting depend on discovery order.**

When two measured runs on one edge end at the same fraction, `left_over` keeps only the `after` value of the first of them. The runs are sorted by their start only, so the first one is whichever partner was found first. The other run's longer extension beside the other edge is then ignored. An uncovered gap within the gap tolerance can be reported as open or suppressed depending on that order.

For example, on a 10 mm edge with covered runs `([0, 0.5], [0, 0])`, `([0, 0.5], [0, 0.024])` and `([0.502, 1], [0, 0])`, the 0.02 mm gap at `[0.5, 0.502]` is reported open in input order. Reversing the first two runs suppresses it, because the 0.024 mm extension is then kept. Keep the largest `after` among runs with the same high end, so the result does not depend on discovery order.
