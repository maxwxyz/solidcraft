# Review findings of 44950, for reading only

## 5101257706 crates/ui-egui/src/drawing_workspace/placement.rs:418

** Minor** · **Functional Correctness** · **Quick win**

**A preview can stay blank when the retry deadline passes between two reads.**

`placement.rs` reads `self.starter.wait()` twice in one changed-preview request. If the deadline passes between those reads, the request is stored as current even though no worker started. Later frames with the same parameters do not retry, so the preview stays blank until the parameters change.

The window is narrow. It needs an earlier refused start that set the wait (`worker.rs:89`), and a deadline that passes between two consecutive reads. Decide from the start result instead of a second `wait()` read. Store the key only when the worker started. Otherwise clear the key, call `ctx.request_repaint_after(self.starter.wait().unwrap_or_default())` and return, so a deadline that has just passed retries on the next frame.

Step by step

1. A changed preview request reads `wait()` and gets a remaining wait, so no worker starts. (crates/ui-egui/src/drawing_workspace/placement.rs:407-413)
2. The retry deadline passes before the next read. (crates/ui-egui/src/worker.rs:76-77)
3. **The second `wait()` read returns `None`, so the code does not return.** (crates/ui-egui/src/drawing_workspace/placement.rs:418-423)
4. The key is stored as current without a worker. (crates/ui-egui/src/drawing_workspace/placement.rs:428)

**Expected** — A request that did not start clears its key and retries after the wait.

**From code** — The stored key blocks the same-parameter retry path, so the preview stays blank.

Suggested fix

```diff
--- "a/crates/ui-egui/src/drawing_workspace/placement.rs"
+++ "b/crates/ui-egui/src/drawing_workspace/placement.rs"
@@ -401,27 +401,27 @@
                 }
                 self.worker = None;
             }
             if changed {
                 self.preview = None;
                 let (tx, rx) = std::sync::mpsc::channel();
-                if self.starter.wait().is_none() {
+                let started = self.starter.wait().is_none() && {
                     let job = (app.session.scratch(), key.1.clone(), ctx.clone());
                     let started = self.starter.start("drawing placement preview", job, move |(session, request, repaint)| {
                         let preview = snapshot_marks(session, &request);
                         let _ = tx.send(preview);
                         repaint.request_repaint();
                     });
-                    if started.is_ok() {
-                        self.worker = Some(rx);
-                    }
-                }
-                if let Some(wait) = self.starter.wait() {
-                    // Not started: nothing is shown for any key, so the next try is for what is asked then.
-                    self.key = None;
-                    ctx.request_repaint_after(wait);
-                    return;
-                }
+                    started.is_ok()
+                };
+                if started {
+                    self.worker = Some(rx);
+                } else {
+                    // Not started: nothing is shown for any key, so the next try is for what is asked then.
+                    self.key = None;
+                    ctx.request_repaint_after(self.starter.wait().unwrap_or_default());
+                    return;
+                }
             }
         }
         #[cfg(target_arch = "wasm32")]
         let _ = (ctx, changed);
```

## 5101257717 crates/ui-egui/src/save_job.rs:1016

** Minor** · **Stability & Availability** · **Quick win**

**Report a refused Save All worker.**

If the 8 MiB stack cannot be allocated, Save All returns without saving or reporting an error. Its toolbar caller ignores the return value (`crates/ui-egui/src/toolbar.rs:1146-1149`). The smaller previous stack could start under some of these conditions: in a bounded Linux probe, eight default-stack threads started, but only six 8 MiB threads started. Report the spawn error so users know their designs remain unsaved.

## 5101257727 crates/ui-egui/src/starting.rs:202

** Minor** · **Stability & Availability** · **Low value**

**Keep the existing stack for file-only workers.**

This shared helper also starts library scans and conversation exports. Those workers now reserve an 8 MiB stack instead of the default stack. Under an address-space limit, a scan can fail to start and remain unavailable until a full refresh (`crates/ui-egui/src/library_places.rs:173-184`, `crates/ui-egui/src/library_places.rs:250-256`). Keep the kernel stack for kernel work and use the previous builder for file-only work. The PR states that file and network threads keep their existing stacks.

