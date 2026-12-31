# Bot-Hinweise zu 44989, Kopf 8556572250dd0608e0d15d9e8f53a6576bf869e7

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5107086873 crates/doc/src/eval.rs:14354

Durchsicht des PR-Managers: am Code bestätigt, nicht nachgestellt. `GAUGE` ist ein `OnceLock`, den nur `cmd::measurements::install` in `Session::with_model` setzt. `solidcraft_exchange::open` baut `Model::new()` ohne Engine, und `solidcraft-cli` nutzt diese Crate. Ein Entwurf, dessen Feature ein gehaltenes Maß liest, scheitert dort. Mit einem Test in crates/exchange zeigen.

** Major** · **Data Integrity & Integration** · **Heavy lift**

**Provide the gauge to standalone document evaluators.**

`solidcraft_exchange::open` creates a bare `Model` (`crates/exchange/src/lib.rs:82-88`). The exchange crate has no engine dependency. Only `Session::with_model` installs the gauge (`crates/engine/src/lib.rs:3494`).

For a design whose later feature reads a kept measurement, this call therefore returns “it could not be measured” (`crates/doc/src/measurements.rs:131-135`). The dependent feature fails, and `Design::snapshot` returns `Error::Evaluation` (`crates/exchange/src/design.rs:85-95`).

Make the measurement implementation available to standalone consumers, through shared code or explicit registration. Moving installation earlier in the session constructor alone does not fix this path.

## 5107086880 crates/doc/src/params.rs:507

** Minor** · **Functional Correctness** · **Quick win**

**Exclude equation-local variables from measurement references.**

If an earlier sketch has a parametric equation such as `x=t, y=0`, keeping a later measurement named `t` makes `check_driven_timeline()` report a false circular reference. The unchanged check at `crates/doc/src/params.rs:611-615` reads `text_exprs()`, which includes equation-local variables.

The new usage scan also counts that local `t` as a measurement use. This makes script export refuse a design whose equations do not use the measurement.

Apply `EquationCurve::hides()` when collecting equation references for both checks. Preserve real parameter references in the range endpoints.

Also applies to: 2903-2903

## 5107086887 crates/doc/src/params.rs:758

** Minor** · **Data Integrity & Integration** · **Quick win**

**Loaded inputs can take a kept measurement's name.**

When a file has a feature input with no name, the load-time allocator in `name_all_feature_inputs` can give it `d1` even when a kept measurement already uses `d1`. That allocator does not count kept measurement names as taken, while `name_feature_inputs` and `driven_names()` do. The two names then refer to different parameters. The name-based edit path refuses the input as a read-only measurement. Reserve the measurement names in the bulk allocator the same way `driven_names()` does.

Step by step

1. A file has a feature input with an empty name and a kept measurement with `param` set to `d1`. The reader accepts both states. (crates/doc/src/format.rs:1856-1857; crates/doc/src/measurements.rs:40-43)
2. `finish_decode` calls `normalise`, which calls `name_all_feature_inputs`. (crates/doc/src/format.rs:1645; crates/doc/src/format.rs:1858-1860)
3. **The `taken` table is built without `self.measurements`, so `d1` is free and the input is given `d1`.** (crates/doc/src/params.rs:805-823)
4. A later name-based edit of `d1` finds `is_driven_param("d1")` true and refuses the edit as a read-only measurement. (crates/doc/src/params.rs:1016-1017; crates/doc/src/params.rs:419-420)

**Expected** — Generated input names skip every kept measurement name, as `name_feature_inputs` does through `driven_names()`.

**From code** — The bulk allocator can assign a measurement's name to an input.

Suggested fix

```diff
         for f in &self.features {
             if let FeatureKind::Sketch { sketch, .. } = &f.kind {
                 for name in sketch.driven_dimension_params() {
                     *taken.entry(name.clone()).or_default() += 1;
                 }
             }
         }
+        for name in self.measurements.iter().filter_map(|m| m.param.as_deref()) {
+            *taken.entry(name.to_string()).or_default() += 1;
+        }
```

With no kept measurements, the loop adds nothing, so the allocation is unchanged. With a measurement named `d1`, `d1` is counted as taken, so the unnamed input receives `d2`.

## 5107086895 crates/engine/src/cmd/component_extract.rs:1516

** Minor** · **Functional Correctness** · **Quick win**

**Keep required measurements anchored to carried features too.**

If a linked part is placed inside and outside the extracted component, its Import travels in `sc.carried` (crates/engine/src/cmd/component_extract.rs:1219-1245). A later feature inside the extracted component can use a measurement of that imported solid.

The Import survives the feature filter, but this filter removes its measurement because `after` is not in `sc.inside`. The dependent expression remains, so the extracted design fails its build check (crates/engine/src/cmd/component_extract.rs:1566-1568).

Include retained `sc.carried` anchor features when selecting required measurements.

## 5107086904 crates/engine/src/cmd/measurements.rs:700

** Minor** · **Functional Correctness** · **Quick win**

**Preserve failed on-demand measurement results for Parameters.**

Keep an unused measurement, then suppress the feature that supplies its measured face. `Steps::measure()` returns a reason, but this branch discards it. `parameters.list` consequently returns neither a value nor an error for the measurement. `measurement.list` reports the reason correctly.

Return the failure alongside the on-demand values and pass it to parameter-row construction. An unavailable measurement must not look like an unevaluated measurement.

## 5107086910 crates/engine/src/cmd/script.rs:660

** Minor** · **Functional Correctness** · **Quick win**

**Exclude metadata for measurements that the script omits.**

An unused measured parameter can have a comment or favorite without entering `measured_in_use()`. Export therefore passes this guard and omits the measurement. However, `timeline_steps` still emits its `parameters.comment` or `parameters.favorite` command at `crates/engine/src/cmd/script.rs:1521-1528`.

Replaying that script fails because the measured parameter does not exist. Filter metadata for omitted measurements, or refuse this case explicitly instead of exporting a script that cannot complete.

## 5107086917 crates/engine/src/lib.rs:3494

Durchsicht: gehört zum selben Thema wie 5107086873, zusammen beheben.

** Minor** · **Functional Correctness** · **Quick win**

**Install the gauge before the initial model evaluation.**

If the first session in a process is `Session::new(doc)` with measured-parameter dependencies, `opened_healing_mode` evaluates the document before reaching this installation (`crates/engine/src/lib.rs:3344`). The unset gauge returns `"it could not be measured"` (`crates/doc/src/measurements.rs:131-135`). Dependent features therefore fail in a valid document.

For an ordinary document without sheet migrations or pattern-name changes, `with_model` returns that failed evaluation without rebuilding it. Creating an empty session first avoids the failure, which also explains why the supplied reopen test does not cover this case.

Install the gauge before evaluation in the document-opening path.

## 5107086925 crates/engine/src/lib.rs:7209

** Minor** · **Functional Correctness** · **Quick win**

**Prepare measurement values after pending model refreshes.**

If an unused kept parameter `M` exists, defer an upstream `timeline.edit`, then create a box with `length: "M"`. This call prepares `M` before the deferred edit is flushed. The flush then evaluates the document and replaces `measured_now` with measurements already used by its expressions (`crates/doc/src/params.rs:340-343`, `crates/doc/src/eval.rs:14365-14375`). Since the box does not exist yet, that replacement removes `M`.

The box checks its expression before adding the feature, so the command fails with an unknown-parameter error (`crates/engine/src/cmd/features.rs:4100-4103`). Retrying works because the deferred refresh has finished.

Run `ready` after the deferred and stale-model refreshes, before command parameters are consumed.

## 5107086931 crates/ui-egui/src/kept_measurements.rs:346

** Minor** · **Functional Correctness** · **Quick win**

**Keep the expression note visible when later geometry loses the measured face.**

The history-step test establishes a row with `state: "lost"` but a valid parameter value of 100 (`crates/engine/src/cmd/markups_tests.rs:1836-1847`). In that case, `row["why"]` exists, so `or_else` never calls `parameter_note`. Even selecting the row cannot show its expression name or measurement step.

Show the parameter context alongside the current loss diagnostic. A missing face in the current model does not mean the history-step parameter is unavailable.

## 5107086940 crates/ui-egui/src/render_workspace_setups.rs:547

** Minor** · **Functional Correctness** · **Quick win**

**Compare measurement inputs before reusing Render bindings.**

Keeping `measured_now` outside this comparison is correct, but persistent `measurements` can now change geometry.

For example, re-pick an in-use distance from a box’s length faces to its width faces. A later box that reads that distance changes size without changing its expression, feature ID, component, or body ordinal. This comparison can still return true.

`refresh_render_revision` then marks the previous CPU Render binding current without explicit revalidation (`crates/ui-egui/src/render_workspace_cpu.rs:476-491`). Include persistent measurement inputs in the source comparison. Continue excluding the derived `measured_now` cache.
