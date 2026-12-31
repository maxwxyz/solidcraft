# Bot-Hinweise zu 44957, Kopf f57a45b77eed9e9553669097be8112b9628730b3

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5107668558 assets/locales/pending/36646-step-archive-root.json:1

Durchsicht: trifft nicht zu. `needs_attribution` in xtask/src/assets.rs lässt `assets/locales/pending/` aus. Nichts ändern, der PR-Manager beantwortet ihn.

** Minor** · **Maintainability & Code Quality** · **Quick win**

**Add the required attribution row for this locale file.**

Neither `ATTRIBUTION.md` nor `attribution/pending/*.md` contains this file's path. Add its author, source, and licence in `attribution/pending/36646-step-archive-root.md`.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset,” with new rows placed in `attribution/pending/&lt;slug&gt;.md`.

## 5107668573 crates/engine/src/cmd/component_link.rs:2914

Durchsicht des PR-Managers: am Code bestätigt, nicht nachgestellt. `remember_read` bekommt in dieser Funktion nur `digest(bytes)` der Hauptdatei, die mitgelesenen Dateien gehen nicht ein.

** Major** · **Data Integrity & Integration** · **Heavy lift**

**Invalidate linked STEP reads when companion files change.**

This resolver makes an existing link depend on companion files, but Line 2927 still records only `digest(bytes)` of the main file. Update Links can then reuse the old geometry without resolving the companions.

Step by step

1. Insert a plain STEP file that creates a source link. Replace that file with a referencing assembly, then run Update Links successfully.
2. The new resolver imports the companion geometry, but `remember_read` records the main-file hash only. (crates/engine/src/cmd/component_link.rs:2914-2927)
3. Change only a companion file.
4. **The next Update Links accepts the old cache entry.** `unchanged_read` compares the main-file hash and the geometry already held by the link. The non-design cache-hit path then skips evaluation. (crates/engine/src/cmd/component_link.rs:2182-2197, crates/engine/src/cmd/component_link.rs:6538-6559)
5. The saved `file_sha256` also describes only the main file, so companion changes do not invalidate that record. (crates/engine/src/cmd/component_link.rs:2393-2395, crates/engine/src/cmd/component_link.rs:6978-6980)

**Expected** — Update Links refreshes the referenced geometry or explicitly refuses the unsupported linked-source transition.

**From code** — The link retains stale geometry. Changing the main file’s bytes or reinserting the assembly can recover it.

Make both the read cache and the saved freshness record account for companion dependencies. Alternatively, refuse or explicitly retire the link when its source gains references. Fixing only the read cache leaves the main-file-only freshness record incorrect.

## 5107668585 crates/engine/src/cmd/file_step_xml.rs:467

** Minor** · **Functional Correctness** · **Quick win**

**Include the reference warnings in the no-geometry error.**

If the XML names an existing STEP part whose geometry requires `missing.stp`, resolution records the missing reference in `files.said` at Line 134. If that leaves no readable geometry, this return includes only `files.unread()`. The reference warnings are appended only at Line 487, which this path never reaches.

The caller receives a generic part-import failure without the missing companion’s name or refusal reason. Include `files.said` in this error so the user can identify the file that must be supplied.

## 5107668595 crates/io/src/formats/write.rs:123

** Minor** · **Functional Correctness** · **Quick win**

**Accept the bare GZip STEP aliases.**

`Format::from_name("step.gz")` resolves to `gz` and returns an error. The same occurs for `stp.gz`. The isolated Rust probe confirmed both results; `part.step.gz` and `part.stp.gz` resolve correctly.

These aliases are registered in `crates/io/src/formats/step.rs:28`. `file.export` also passes an explicit `format` directly to this function (`crates/engine/src/cmd/file.rs:6849-6850`). Thus, adding `format: "step.gz"` to an otherwise valid `.step.gz` export makes it fail.

Match complete registered aliases before extracting the filename extension, or explicitly support bare compound extensions.

## 5107668608 crates/io/src/step_anchors.rs:280

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**A failed link can still import an unrelated part.**

When a link to a file fails, the importer still follows that file's own links. Products reached only this way are kept and imported as separate roots. Keep the products only when the resolved links of the assembly use them.

For example, `main.stp` refers to `b.stp#B`, and `b.stp` refers to `c.stp#C`. If `b.stp` has no anchor `B`, the main link is reported as missed. The import still follows B's link to C and keeps C. The result contains C without B. The same thing happens when B's reference to C is not used by any record in B, if the policy keeps unused references. The policy for unused references is not settled in the module comments, so only the missed-link case is stated as a defect here.

Required behavior: products should come in only when the assembly reaches them through a resolved link. Products reached only from an unresolved file, or from a link the assembly does not use, should stay out.

Regression check: use three files. Make `main.stp` refer only to `b.stp#B`. Make `b.stp` refer to `c.stp#C`. Give B and C distinct solids. Remove anchor `B` from `b.stp`, then open `main.stp` through `doc.open` and `file.insert_step`. The import should not add a body from C.

Step by step

1. `main.stp` refers to `b.stp#B`. The anchor lookup for `B` fails. (crates/io/src/step_anchors.rs:247-249)
2. The failed lookup returns an error. `b.stp` remains in the loaded files. (crates/io/src/step_anchors.rs:206)
3. **`run()` still follows every REFERENCE entry in `b.stp`, including its reference to `c.stp#C`.** (crates/io/src/step_anchors.rs:274-292)
4. The bound target of that reference is C's product. `targets()` marks it as used, and `unused_definitions()` keeps it. (solidcore/crates/solidcore-record/src/step/p21/links.rs:480-508)
5. C's product has no parent in the joined file, so the importer treats it as a root. (crates/kernel-solidcore/src/step_in/mod.rs:3169-3173)

**Expected** — Only products reached through the assembly's resolved links are imported. C is not imported.

**From code** — C's product is kept and imported as a separate root, with no placement from any linked file.

## 5107668620 crates/io/src/step_files.rs:75

** Minor** · **Security & Privacy** · ** Detected with Advanced Tier** · **Poor tradeoff**

**Path Traversal**

**Reachability:** External  
**Exploitability:** Difficult  
**CWE:** [CWE-367](https://cwe.mitre.org/data/definitions/367.html) — Time-of-check Time-of-use (TOCTOU) Race Condition

[View Security blast radius](https://app.coderabbit.ai/change-stack/tangency-labs/solidcraft/pull/44957/commits/f57a45b77eed9e9553669097be8112b9628730b3/runs/e5ff1a88-6045-48ed-aa18-599cab083456/blast-radius?scope=ghh_OusAJGA4HG8ljoOV0wJvVx8NmnZIjc2DdjmxOu0xZWA&securityFinding=ecac9f4a1cf129abfebf3d4b)

**Bind companion-file reads to the checked filesystem object.**

The companion-file read checks containment on a canonical pathname, then opens that pathname later. A process with write access to the import folder can replace a checked component with a symlink in the gap. Canonicalization returns a string, not the checked object, so the read can reach a file outside the folder. This breaks the invariant stated at crates/io/src/step_files.rs:59-60: "a link changed after this check changes nothing."

The path is attacker-influenced. The `below` name comes from the STEP file, and the module header says names in a file are untrusted.

The sequence is:
- crates/io/src/step_files.rs:63-69 canonicalizes the folder and the target, then requires `found.starts_with(folder)`.
- crates/io/src/step_files.rs:75 passes the resulting string to `limits::read`.
- `limits::read` calls `vfs::len` (crates/io/src/limits.rs:363-367), then `vfs::read` (crates/io/src/vfs.rs:36-53).
- `vfs::read` calls `std::fs::metadata` and `std::fs::File::open` on that string. Both follow symlinks. The handle check at crates/io/src/vfs.rs:49 only confirms that the opened object is a regular file. It does not check folder containment.

The XML companion check in crates/io/src/step_links.rs:711-712 uses the same canonicalize-then-check pattern. Its read path is not traced here.

Open the file relative to a trusted directory handle. Enforce containment during resolution of each path component, including symlinks. Run the file-type and size checks on that handle, and read from that handle. Canonicalizing the path first does not fix this.

## 5107668634 crates/io/src/step_package.rs:235

** Minor** · **Functional Correctness** · **Quick win**

**Exclude comments before choosing how to parse root names.**

For this index line:

```text
Names = a.stp ; previous root was "b.stp"
```

the function returns only `b.stp`. An isolated probe confirmed this result. If both files exist, `main_file` selects the file named in the comment instead of `a.stp`.

Stop at the first semicolon outside quotes. Then parse names from the remaining value. Keep semicolons inside quoted filenames.

## 5107668646 crates/io/src/step_package.rs:241

** Minor** · **Performance & Scalability** · **Quick win**

**Index-name parsing grows quadratically and ignores Cancel.**

`root_names` checks each new name against every earlier name. A crafted `stpa.ini` with tens of thousands of names therefore makes the open slow. Parsing does not check for cancellation, so Cancel cannot stop the scan. In the browser, the import runs on the page's thread, so a large index can freeze the page until the scan ends.

Use a set for the duplicate check. This keeps first-seen order and removes the linear scan.

Suggested fix

```diff
 fn root_names(index: &[u8]) -> Vec<String> {
     let text = String::from_utf8_lossy(index);
-    let (mut here, mut names) = (false, Vec::new());
+    let (mut here, mut names, mut seen) = (false, Vec::new(), BTreeSet::new());
     for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
@@
             for name in given.into_iter().filter(|name| !name.is_empty()) {
                 let name = name.replace('\\', "/");
                 let name = name.strip_prefix("./").unwrap_or(&name).to_owned();
-                if !names.contains(&name) {
+                if seen.insert(name.clone()) {
                     names.push(name);
                 }
             }
```

Also make `root_names` return `Result<Vec<String>, Error>`. Check `solidcraft_kernel::watch::cancelled()` in its line loop and return `Error::Cancelled`, as `main_file` does at line 205. `main_file` must propagate that error. Any cap on the number of names is a separate policy decision, and it must state what happens to names beyond the cap.

## 5107668658 crates/ui-egui/src/file_load.rs:2883

Durchsicht: am Code bestätigt, nicht übersetzt. `queue` gibt es nur mit `#[cfg(not(target_arch = "wasm32"))]`, `show_root_question` ruft es ohne diese Bedingung auf. Der Browser-Bau scheitert dann. Mit `cargo xtask wasm` prüfen.

** Major** · **Functional Correctness** · **Quick win**

**Use a target-compatible path to resume the request.**

`queue` is defined only under `#[cfg(not(target_arch = "wasm32"))]` at crates/ui-egui/src/file_load.rs:1315-1316. This unconditional call therefore prevents the browser target from compiling, even when no root dialog opens.

Keep `queue` for native builds and use the browser request path under the corresponding target guard. `imports_waiting()` already retains uploaded bytes while the root question is pending.

## 5107668674 crates/ui-egui/src/toolbar.rs:1435

Durchsicht: am Code bestätigt, nicht ausgeführt. `STEP_EXTS` ist jetzt ["step", "stpz"], der Test erwartet nur "step".

** Major** · **Functional Correctness** · **Quick win**

**Update the toolbar test for the new extension list.**

The STEP shortcut now passes `["step", "stpz"]`, but `each_export_format_has_a_key_that_starts_it` still expects only `["step"]` (crates/ui-egui/src/toolbar.rs:4681-4698). The enabled test will fail in the UI test workflow. Update the assertion to check both extensions. This result is derived from source; the test was not run.

## 5107668681 docs/book/src/guide/files.md:214

** Minor** · **Functional Correctness** · **Quick win**

**Include the `ISO-10303.p21` selection rule.**

Without `stpa.ini`, an archive containing `ISO-10303.p21` and two unrelated STEP files opens `ISO-10303.p21` without asking. These instructions instead promise a choice when several files remain unreferenced. The implementation gives that filename priority before checking references (`crates/io/src/step_package.rs:197-208`).

List the selection order already documented in `docs/step-import.md`: metadata, `ISO-10303.p21`, the sole STEP file, then the sole unreferenced file.

## 5107668694 solidcore/crates/solidcore-record/src/step/p21/links.rs:337

** Minor** · **Data Integrity & Integration** · **Quick win**

**Treat scalar representation attributes as required dependencies.**

`SHAPE_DEFINITION_REPRESENTATION` and `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION` also match this suffix, but their second attribute is a scalar reference, not an item list. `left_out` therefore skips a required dependency.

In an isolated probe, an unresolved `#2` changed `SHAPE_DEFINITION_REPRESENTATION(#4,#2)` into `SHAPE_DEFINITION_REPRESENTATION(#4)`. The parser accepts that syntax, but the result lacks a required STEP attribute. Restrict item removal to aggregate attributes. Omit the whole entity when a required scalar reference is lost.

## 5107668702 solidcore/crates/solidcore-record/src/step/p21/links.rs:602

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Remove bodies used only by dropped representations.**

When a linked file has an unused product, `unused_bodies` drops that product's representation but keeps the solid it lists. The solid stays in the joined file, unreferenced. If no retained representation yields a planned body, the importer reads unreferenced solids as unlisted topology. The result is one extra body in an otherwise empty import. The user can delete it, but the import then contains geometry from a product the join excludes.

Extend `unused_bodies` so it also collects solids that only dropped representations list. Keep any solid that a retained representation or a link target uses. Remove these solids in the same `left_out` pass as the representations.

Trigger and effect

1. A root file links to a linked file. The linked file has an unused product whose representation lists a valid solid. (links.rs:528-617)
2. `unused_bodies` drops that representation. The solid it lists stays in the joined text. (links.rs:601-603, 616)
3. **The solid is no longer referenced, but it is not removed.** `join` seeds `left_out` only with the representations. (links.rs:749-750)
4. The importer reads unlisted topology only when no body is planned. The unreferenced solid is then a root and is imported. (step_in/mod.rs:3234-3246; topology.rs:166-196)

**Expected** — The unused product contributes no body.

**From code** — Its solid remains in the joined text and is imported as a stray body when no retained product yields a planned body.

## 5107668708 solidcore/crates/solidcore-record/src/step/p21/links.rs:724

** Minor** · **Data Integrity & Integration** · **Quick win**

**Comments beside a removed list item make the joined STEP text invalid.**

When an unresolved link is removed from a list, `Joining::write` looks for the adjacent comma using whitespace trimming only. A STEP comment between the comma and the item stops that search. The output then keeps a stray comma, such as `(/*c*/,#4)` or `(#4,/*c*/)`, which does not parse. (solidcore/crates/solidcore-record/src/step/p21/links.rs:717-726)

The STEP import then fails with the parse error and opens nothing from the file. The import path returns that error when no sketch-only fallback applies. (crates/engine/src/cmd/file.rs:1023-1036) The join is meant to keep the rest of the assembly open when a reference is unresolved. This case breaks that behavior. The failure needs both an unresolved link in a list and a comment directly beside that item. Supplying the missing file or removing the comment avoids it. No wrong geometry is saved.

When an item is removed, find its adjacent separator with the lexer so that comments are skipped. Alternatively, write the filtered list structurally from its parsed items. Either change must keep `(#2/*c*/,#4)`, `(#4,/*c*/#2)` and `(#2,#4)` valid.
