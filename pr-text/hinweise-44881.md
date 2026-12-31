# Bot-Hinweise zu 44881, Kopf da32e9025a6b0d757acf23967561df07d9b8205a

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5105679191 crates/doc/src/document.rs:1670

** Minor** · **Data Integrity & Integration** · **Quick win**

**Synchronize `thin.curves` with the stabilized profile selection.**

With `exact_regions` omitted, this new walk can expand an outline selection without updating the curves used to name its sides. Stabilize the selection before capturing `thin.curves`, or refresh that list afterward. Apply the same correction when editing the profile selection.


Step by step




1. Create a drawn rectangle crossed by a projected reference line. Create a centered thin wall from an index or point in its left half.
2. `thin_param` records the left half’s curves. This list lacks the rectangle’s right side. (crates/engine/src/cmd/features.rs:3408-3411)
3. **The newly enabled `stable_profiles` call expands the selection to the whole drawn rectangle but leaves `thin.curves` unchanged.** (crates/engine/src/cmd/features.rs:1125-1126, crates/engine/src/cmd/features.rs:1741)
4. Evaluation builds the full outline, but side naming still uses the original curve list. The right side’s offset faces therefore receive no curve role. (crates/doc/src/eval.rs:26806-26811, crates/doc/src/eval.rs:27376-27386, crates/doc/src/lineage.rs:800-810)

**Expected** — The built outline and its side-naming curves agree.

**From code** — Before this change, both describe the left half. After this change, geometry describes the whole rectangle while naming still describes the left half.
