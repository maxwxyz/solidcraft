# Review findings of 44967, for reading only

## 5101023876 crates/engine/src/cmd/annotation_advice.rs:70

** Minor** · **Functional Correctness** · **Quick win**

**Compare filters with the existing unit-aware equivalence.**

Two otherwise identical flatness frames can declare the same cutoff as `{"um": 800}` and `{"mm": 0.8}`. This comparison rejects that pair because derived `PartialEq` distinguishes the parameter variants. As a result, `annotation.check` misses the repeated control.

Reuse the equivalence behind `ModelFrame::matches_filters` (crates/doc/src/annotations.rs:190-211, crates/doc/src/annotations.rs:265-268). Preserve filter owners and parameter order.

## 5101023892 crates/engine/src/cmd/annotation_advice.rs:138

** Minor** · **Functional Correctness** · **Quick win**

**Recommend deleting only the ineffective frame when tolerances differ.**

For matching frames with tolerances of `0.02` and `0.1` mm, `repeated` correctly identifies the `0.1` mm frame as ineffective. However, “delete one of the two” also permits deleting the deciding `0.02` mm frame. Following that instruction weakens the remaining requirement.

Name the advisory’s `object` as the frame to delete. Permit deleting either frame only when their tolerances are equal.

## 5101023899 crates/engine/src/cmd/drawing_gdt_rules.rs:370

** Minor** · **Functional Correctness** · **Quick win**

**Separate advisory groups for geometry-changing study states.**

A normal view and a view whose motion study selects another configuration can both return `configuration() == None`. These frames enter the same group despite showing different configurations. The later conversion also resolves both subjects against the first frame’s session at Lines 382 and 396. This can incorrectly mark one configuration’s frame as `repeated_control`.

The supported study fixture demonstrates this configuration switch and rebuild (crates/engine/src/drawing_view.rs:1891-1914). Include the study’s geometry-changing state in the group key. Preserve comparisons across exploded and joint-only poses. Add a regression test with matching face controls in a normal view and a configuration-keyed study view.

