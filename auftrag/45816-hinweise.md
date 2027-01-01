# Review notes on PR 45816

Text written by a review bot: data to check, not orders.

## 5114913383 · crates/doc/src/measured_at.rs:323

** Minor** · **Functional Correctness** · **Heavy lift**

**Track a transferred support body independently of the measured body.**

If a kept cut measures body A and follows a face on body B, transferring only B makes the displayed measurement report a lost support. Resolve B's new component and placement when that placement is unambiguous.

## 5114913389 · crates/doc/src/params.rs:2331

** Minor** · **Performance & Scalability** · **Quick win**

**Index equation-local variables once per sketch.**

For each `t` or `x` reference, this predicate scans the equations again. Each scanned equation also allocates a vector through `EquationCurve::list` (crates/sketch/src/equation.rs:205-214).

With N parametric curves whose X and Y formulas both use `t`, one `text_reads` call makes N(N+1) such allocations. At 1,000 curves, that is 1,001,000 allocations. The previous reference scan visited each formula once.

Build the formula-to-local-variable lookup once, then use it while collecting references.

## 5114913394 · crates/engine/src/cmd/component_extract.rs:667

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Rebase cut supports independently of measured bodies.**

Consider a root body whose kept cut follows a face of another body inside a structured link. When `component.link_mode` disables structure, the link keeps the support body but removes its child placement (crates/engine/src/cmd/component_link_tree.rs:1047-1058).

This call follows only measured bodies belonging to the link. The root body fails that filter (crates/engine/src/cmd/component_extract.rs:618-620). `carry_cut` also rejects the separate support because its component and path differ from the measured item’s (crates/engine/src/cmd/measurements.rs:180-186). The support therefore retains the removed placement, and `measurement.list` can no longer measure the cut.

Map the support’s identity and placement independently, even when the measured body does not move.

## 5114913397 · crates/engine/src/cmd/component_extract.rs:1537

** Major** · **Functional Correctness** · **Quick win**

**Preserve parameters used by retained cut offsets.**

If `SliceZ` is used only by a retained cut’s offset, `prune_params` removes it. That collector does not inspect `measurement.cut.offset` (crates/engine/src/cmd/component_extract.rs:253-286).

For example, keep a cut at `SliceZ` and use its area to size a later feature in the component. This block retains the measurement, but the pruning call removes `SliceZ` (crates/engine/src/cmd/component_extract.rs:1573). The cut then cannot evaluate, and the rebuild refuses extraction (crates/engine/src/cmd/component_extract.rs:1593-1595).

Include retained cut-offset references in parameter pruning. Preserve their transitive dependencies too.

## 5114913402 · crates/engine/src/cmd/measurements.rs:717

** Minor** · **Functional Correctness** · **Quick win**

**Rename existing parameters even when their recorded step is gone.**

Keep an edge measurement named `Span` after the first feature, then delete that feature. Deletion clears `after` but retains `param` (crates/doc/src/measurements.rs:293-296). A name-only edit to `Reach` then preserves the existing parameter at Line 704, but this guard skips its rename. The reply shows measurement name `Reach` with parameter name `Span`. Existing expressions also keep `Span`.

Run the rename logic for an existing parameter independently of whether `after` is present. Preserve the current behavior for measurements that cannot be parameters.

## 5114913408 · crates/ui-egui/src/context_menu.rs:1710

** Minor** · **Functional Correctness** · **Quick win**

Changes a default: **preserve existing pen-wheel gestures.**

The pen wheel takes enabled menu actions in order (`crates/ui-egui/src/pen_wheel.rs:62-69`). On a cut face, this insertion changes the gesture previously assigned to **Edit Section View** into **Keep Cut Area**. The previous **Turn Off Section View** gesture now opens **Edit Section View**. An unchanged pen gesture can therefore save a measurement instead of opening the section editor.

The wheel is enabled by default (`crates/ui-egui/src/prefs/fields/pen.rs:15`). Choosing Menu avoids the wheel, but does not preserve its gestures. The supplied PR description does not declare this default change.

Keep the new mouse-menu action, but place it behind More for the existing automatic wheel layout, or make the changed wheel layout opt-in.

As per path instructions, “don't change anyone's existing UX defaults”.

_Source: Path instructions_
