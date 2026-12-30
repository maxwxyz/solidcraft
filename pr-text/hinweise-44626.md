# Review findings of 44626, for reading only

## 5098824882 crates/kernel-solidcore/src/step_in/pmi.rs:97

** Minor** · **Performance & Scalability** · **Quick win**

**Avoid copying the full name for every reference.**

`at` clones the complete `Param::Str` before `text` takes 64 characters. Each repeated `APPLIED_DOCUMENT_REFERENCE` repeats this work, including duplicate names that the output later discards.

An isolated parser/helper probe with a 2 MiB name and 4,000 references copied approximately 8.4 GB during name lookup and took 720 ms. Halving both inputs took 140 ms. The eight-name output limit does not bound this work.

Borrow parameters instead of cloning them. Cache resolved document and context names so repeated references do not repeat cleanup.

## 5098824893 crates/kernel-solidcore/src/step_in/pmi.rs:100

** Major** · **Data Integrity & Integration** · **Quick win**

**A crafted STEP standard name can make the saved design fail to open.**

A standard name that keeps a space between control characters becomes blank after cleanup, but it is still stored. The validator then rejects it. Remove control characters before trimming, and drop a name that is empty after trimming.

Suggested fix

```diff
--- "a/crates/kernel-solidcore/src/step_in/pmi.rs"
+++ "b/crates/kernel-solidcore/src/step_in/pmi.rs"
@@ -96,8 +96,9 @@
 fn standards(ex: &Exchange) -> Vec<String> {
     let at = |id: u64, name: &str, param: usize| ex.get(id).filter(|e| e.name() == name)?.params().get(param).cloned();
     let text = |id: u64, name: &str, param: usize| -> Option<String> {
-        let text: String = at(id, name, param)?.as_str()?.trim().chars().filter(|c| !c.is_control()).take(MAX_STANDARD_CHARS).collect();
+        let kept: String = at(id, name, param)?.as_str()?.chars().filter(|c| !c.is_control()).collect();
+        let text: String = kept.trim().chars().take(MAX_STANDARD_CHARS).collect();
         (!text.is_empty()).then_some(text)
     };
     let mut stands_for: BTreeMap = BTreeMap::new();
     for e in ex.entities.values().filter(|e| e.name() == "DOCUMENT_PRODUCT_EQUIVALENCE") {
```

Step by step

1. A STEP file names a PMI document whose name is `\X2\000100200001\X0\`, which decodes to U+0001, space, U+0001. (solidcore/crates/solidcore-record/src/step/p21.rs:898-901)
2. **`text` trims before it removes control characters. The trim does not remove the interior space, so the name becomes `" "`.** (crates/kernel-solidcore/src/step_in/pmi.rs:99-100)
3. `add_step_pmi` stores the blank name on the new plane. (crates/engine/src/cmd/annotation_import.rs:112-115)
4. Each datum or tolerance probe calls `validate()`, which rejects the blank name. Those items are reported as not imported. (crates/engine/src/cmd/annotation_import.rs:227-229; crates/doc/src/annotations.rs:356-361, 393-395)
5. The design saves with the blank name. Reopening deserializes the annotations, runs `validate()` again, and fails the whole design. (crates/doc/src/annotations.rs:387-391; crates/doc/src/format.rs:710)

**Expected** — The blank name is dropped, and the PMI imports on a valid plane.

**From code** — The blank name is stored, every later annotation add fails, and the saved file cannot be reopened.

## 5098824907 crates/ui-egui/src/model_gdt.rs:590

** Minor** · **Functional Correctness** · **Quick win**

**Show source-file standards only for the plane the tool will use.**

In Annotation Plane, select an imported annotation plane, then pick a face in the same component. `on()` still returns the imported plane, so the **File** row shows that plane's source standard. However, `plane_commands` uses the picked face and creates a new plane with `source_standards: None` (crates/ui-egui/src/model_gdt.rs:620-637, crates/engine/src/cmd/annotation.rs:185-195).

When `k.what == What::Plane` and the tool has a pick, pass `None` for the source plane. Keep the existing lookup when the tool reuses an annotation plane.

