# Bot-Hinweise zu 45075, Kopf 9bf1362a1509d828757d9c26f5ad3782192d2870

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5106025583 crates/engine/src/cmd/component_clone_assembly.rs:366

** Major** · **Data Integrity & Integration** · **Quick win**

**Remap the primary construction feature of copied published references.**

When a component publishes its own construction plane or axis, `copied_snap` keeps the source feature id. The copy stores the reference with that id. The copied component does not own the feature, so resolving the reference fails with "construction plane is not on this component" (or "construction axis ... in this component"). The copy still reports success, and it reports no skipped reference.

`copied_snap` rewrites the secondary alignment and sketch feature ids, but it leaves the primary construction feature unchanged. Remap the primary feature through `features` as well:

## 5106025589 crates/engine/src/cmd/occurrence_replace.rs:138

** Major** · **Data Integrity & Integration** · **Heavy lift**

**Refuse replacement if cleanup deletes features outside the old component.**

A supported workflow creates a sketch in one component and extrudes it in another (`crates/engine/src/cmd/component_extract.rs:3649-3657`). Replacing the sketch owner's last occurrence can silently delete that outside extrusion.

`delete_components` calls `remove_component_tree`, which also deletes sketch consumers (`crates/doc/src/component_removal.rs:213-222`, `crates/doc/src/document.rs:11943-11949`). The later `broken` check examines remaining model results only (`crates/engine/src/cmd/mod.rs:617-625`). A deleted extrusion therefore produces no replacement problem.

The preview names only the removed component, not the lost extrusion. Undo can restore the design, but replacement should first identify and refuse these outside deletions. Compare outside feature IDs before and after cleanup, or retain the old component while outside features depend on it.

## 5106025592 crates/io/src/urdf.rs:2023

** Major** · **Data Integrity & Integration** · **Heavy lift**

**Select the moving link behind a forwarded reference.**

When a flexible subassembly forwards a moving child’s reference, the stored joint side can have an empty `inside` path. `on_copy` returns before following the reference, so export attaches the joint to the subassembly link instead of the moving child. The solver follows the reference before selecting the moving copy (crates/doc/src/joints_placed.rs:1083-1112). The exported robot therefore has different motion from the design.

Resolve the forwarded path before choosing the exported link. Preserve the existing behavior for references on the subassembly itself.
