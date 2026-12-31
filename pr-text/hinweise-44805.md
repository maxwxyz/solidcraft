# Bot-Hinweise zu 44805, Kopf 41a229ce7ddfb348de44300975894902f0109892

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5106768680 crates/doc/src/project.rs:2508

Durchsicht: alle punktbasierten Verknüpfungen haben dieselbe Regel, PR 44331 arbeitet für Helix und Isoparametric Curve daran. Vor einer Änderung dort nachsehen.

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Preserve the selected face’s identity across rebuilds.**

Consider the existing X-axis cylinder fixture: radius 10, length 40, and a wall pick at `(20, 0, 10)` with angle 30°. If the radius becomes 40, that saved point is 20 mm from an end cap but 30 mm from the selected wall. This lookup selects the cap.

The cap has no 30° draft curve. Resolution fails, and refresh marks the link lost while retaining its previous curves (`crates/doc/src/project.rs:2519-2536`, `crates/doc/src/project.rs:4962-4964`). The cylindrical wall still has two valid draft curves.

Sibling point-based links use the same proximity rule. The new DraftCurve link nevertheless needs to meet its stated body-update contract. Store a face name beside each point, as Face links do. Resolve the name first and use the point only for recovery.

## 5106768685 crates/engine/src/cmd/component_clone.rs:2238

Durchsicht: betrifft auch die Geschwister, also schon vorhandenes Verhalten. Als Issue-Text ablegen, falls es auf main nachstellbar ist.

** Minor** · **Functional Correctness** · **Heavy lift**

**Pasting a component into another design refuses draft curves on placed copies.**

A draft curve can store its body under a placed name such as `Block (Part:2)`. The copy's `bodies` map contains the names of its features' bodies, not the placed name. The shared external-link check in the link arm therefore reports that body as external. When the copy targets another design, that notice causes the paste to fail, even when the referenced occurrence is part of the copied graph.

The same exact-name check already applies to Edge, Face, Body, Vertex, Iso, Helix, and Spun links in that arm. Fix the placed-name resolution once in the shared arm. Resolve a placed body name to its copied body and placement before the external check. Use the same resolution when `remap_link` rewrites the link, so the copied link points at the copied body.

Step by step

1. The user creates a draft curve on a placed copy, such as `Block (Part:2)`. (crates/doc/src/project.rs:2538; crates/doc/src/eval.rs:48283-48317)
2. The user copies the component into another design. (crates/engine/src/cmd/component_clone.rs:2384)
3. The copy's `bodies` map is built from feature-recorded names. It holds `Block`, not `Block (Part:2)`. (crates/engine/src/cmd/component_clone.rs:1196-1229)
4. **The shared arm checks `bodies.contains_key("Block (Part:2)")`, gets false, and records an external linked body.** (crates/engine/src/cmd/component_clone.rs:2231-2242)
5. Because the copy targets another design, the notice becomes a refusal. (crates/engine/src/cmd/component_clone.rs:2384-2392, 2764-2766)

**Expected** — The copy resolves `Block (Part:2)` to the copied body that is part of the copy, and it proceeds.

**From code** — The lookup has no placed-name case, so the copy is refused.

## 5106768692 crates/engine/src/frames.rs:317

Durchsicht: gehört zum selben Thema wie 5106768707, beide zusammen beheben und mit einem gedrehten Bauteil testen.

** Minor** · **Functional Correctness** · **Quick win**

**Map named and default pull directions into the sketch frame.**

`HereDir` transforms numeric vectors only (`crates/engine/src/frames.rs:1078-1088`). Thus `"pull": "Z"` remains unchanged, while `[0,0,1]` is inverse-rotated. An omitted `pull` also bypasses mapping and becomes local Z in `crates/engine/src/cmd/sketch_draft_curve.rs:49-51`.

For a radius-10 sphere in a component whose local +Z points along world +X, angle 30 produces a circle at world x=5 with `"Z"`, but at world z=5 with `[0,0,1]`. These documented forms must select the same pull direction.

Expand named axes and the omitted default to world vectors before mapping. Add a rotated-component regression test; the current moved-part test covers translation only.

## 5106768699 crates/kernel-solidcore/src/draft_curve.rs:23

** Minor** · **Functional Correctness** · **Quick win**

**Preserve body-conversion errors instead of reporting a mesh input.**

If conversion rejects a non-mesh body or stops for cancellation or exhausted fuel, `ops_body()` discards the error through `.ok()` (crates/kernel-solidcore/src/body.rs:2833-2866). This branch then returns `KernelError::Invalid` with a false mesh diagnosis. It also loses the `KernelError::Stopped` classification for cancelled work.

Use `ops_body_result()` and reserve this message for its mesh-error closure.

## 5106768707 crates/ui-egui/src/dialogs_draft_curve.rs:160

Durchsicht des PR-Managers: am Code bestätigt, nicht nachgestellt. `edit` ruft `for_link` ohne `Refill`, deshalb liefert `stored_frames` nichts und der gespeicherte Flächenpunkt wird als Weltpunkt gesucht. Die Zugrichtung wird mit den Weltachsen verglichen oder roh übernommen, `HereDir` rechnet sie beim OK noch einmal in den Rahmen der Skizze um. `dialogs_helix::edit` und `dialogs_offset_curve::edit` auf main aebc7b8a6f haben denselben Weg für die Flächen, dort nichts ändern, nur melden.

** Major** · **Data Integrity & Integration** · **Quick win**

**Convert saved link coordinates to world coordinates before filling the editor.**

Saved faces and pull directions use the sketch’s author frame. World-state placement leaves those link values unchanged (crates/doc/src/eval.rs:48749-48763). This code instead treats the faces as world points and matches the saved pull against global axes.

For a translated component, the face lookup can return nothing and leave Faces empty. For a rotated component, an unchanged edit can silently change the pull direction.

Step by step

1. Create a sphere and its draft-curve sketch in a component rotated 90° about Y. The saved local +Z pull points along world +X.
2. **The editor restores that local +Z value as global Z.** (crates/ui-egui/src/dialogs_draft_curve.rs:157-168)
3. OK sends the global Z vector. `HereDir` applies the inverse sketch frame again, changing the saved pull and resulting curve. (crates/ui-egui/src/dialogs_draft_curve.rs:134-144, crates/engine/src/frames.rs:317, crates/engine/src/frames.rs:2690-2693)

**Expected:** Opening and confirming the editor preserves the curve.

**From code:** The unchanged edit changes its direction.

Map both the saved face points and the saved pull into world coordinates before constructing the edit inputs. Enabling face refill alone does not correct the pull direction.

## 5106768709 crates/ui-egui/src/dialogs.rs:10422

** Minor** · **Functional Correctness** · **Quick win**

**Clear the stored pull direction as well as the link.**

With remembered values enabled, edit a curve with a non-axis pull direction, then start a new curve and clear its default Z pick. The new dialog uses the previous curve’s hidden pull direction instead of asking for one. Clear `o.pull` when recalling the new dialog.

## 5106768711 crates/ui-egui/src/timeline_2d/deps.rs:788

Durchsicht: betrifft auch die Geschwister (Edge, Face, Vertex, Iso, Helix, Spun). Nur ändern, wenn es klein bleibt, sonst als Issue-Text ablegen.

** Minor** · **Functional Correctness** · **Heavy lift**

**Draft angle curves on a second occurrence lose their producer link.**

A draft curve on a second occurrence stores the placed body name, such as `Block (Part:2)`. `body_producers` is keyed by the definition name, such as `Block`. The raw lookup at `crates/ui-egui/src/timeline_2d/deps.rs:790` finds no producer, so the sketch gets no prerequisite edge to the feature that makes the body. The dependency sets built from that edge then omit the producer. These sets drive the movable range and the dependent columns (`deps.rs:372-382`, `canvas.rs:2008-2014`).

Resolve the placed name to its definition name before the `body_producers` lookup. Make this change once in the shared arm. It also governs the sibling variants (`Edge`, `Face`, `Vertex`, `Iso`, `Helix`, `Spun`). `FaceOffset` at `deps.rs:799` uses the same lookup and needs the same change.

Step by step

1. A sketch links a draft curve on the second occurrence of `Block`. The body name is stored as `Block (Part:2)`. (`crates/doc/src/project.rs:2538`)
2. The copy is placed into the sketch state under that name. (`crates/doc/src/eval.rs:48295-48317`)
3. The dependency graph looks up the body name in `body_producers`. Producers are keyed by definition name. (`crates/ui-egui/src/timeline_2d/deps.rs:290-300`)
4. **The lookup for `Block (Part:2)` misses, so no producer prerequisite is added.** (`crates/ui-egui/src/timeline_2d/deps.rs:790`)

**Expected** — The sketch depends on the feature that produces the placed body.

**From code** — The sketch has no edge to that feature, so the movable range and dependent sets omit it.

## 5106768714 solidcore/crates/solidcore-kernel/src/query/isocline/field.rs:440

** Minor** · **Stability & Availability** · **Quick win**

**Pass cancellation through field construction and refinement.**

This call selects the decomposition wrapper with a no-op poll. `Field::new` then processes every patch without access to `Kernel`. Curve refinement also has no cancellation poll (`solidcore/crates/solidcore-kernel/src/query/isocline/shape.rs:554-575`).

Cancellation must wait until this work finishes. Refinement after the final search poll can finish without observing cancellation at all.

Pass the kernel or a polling callback through these stages. Use `decompose_to_bez_with_poll` and poll the patch and refinement loops. As per coding guidelines, certificates must “poll the kernel's cancel token.”

## 5106768720 solidcore/crates/solidcore-kernel/src/query/isocline/field.rs:678

** Minor** · **Functional Correctness** · **Quick win**

**A diagonal pull can silently drop a draft-angle region.**

The defect needs all three conditions:

- The pull is exactly `±(1,1,1)/√3`.
- The angle satisfies `|angle| > 45°`.
- The mean of the rectangle's control normals is parallel to the pull within `1e-9` of its length. A zero mean also qualifies.

Under these conditions, `side_of` can return `Below` for a rectangle that the draft angle crosses. The search then skips that rectangle, and its curves are not produced and not reported as unclear.

The first fallback, `d.canonical_axis_direction().cross(d)`, is always zero. The second fallback is zero only on the diagonal. Both return `None`, so `unwrap_or(d)` sets `aside` to `d`. The `Below` test then checks only the sign of each normal's dot product with `d`. It can pass for a net whose normals lie on both sides of the angle. A symmetric dome whose axis is the cube diagonal, pulled along that axis at an angle above 45°, is one example.

Use a perpendicular axis that cannot be parallel to the pull. Return `None` (undecided) when no such direction exists. A perpendicular `aside` makes `m` a supporting plane of the allowed-normal cone, so `Below` stays sound.

Suggested fix

```diff
--- "a/solidcore/crates/solidcore-kernel/src/query/isocline/field.rs"
+++ "b/solidcore/crates/solidcore-kernel/src/query/isocline/field.rs"
@@ -669,13 +669,19 @@
             return Some(Side::Above);
         }
         // the plane that touches the cone on the side the normals lie to
         let mean = net.all().fold(Vec3::ZERO, |m, n| m + *n);
         let aside = mean - d * mean.dot(d);
+        // The world axis whose component of `d` is smallest. Its cross with `d` is nonzero for any nonzero `d`.
+        let axis = if d.x.abs() <= d.y.abs() && d.x.abs() <= d.z.abs() {
+            Vec3::new(1.0, 0.0, 0.0)
+        } else if d.y.abs() <= d.z.abs() {
+            Vec3::new(0.0, 1.0, 0.0)
+        } else {
+            Vec3::new(0.0, 0.0, 1.0)
+        };
         let aside = unit(aside)
             .filter(|_| aside.length() > 1e-9 * mean.length())
-            .or_else(|| unit(d.canonical_axis_direction().cross(d)))
-            .or_else(|| unit(Vec3::new(d.z, d.x, d.y).cross(d)))
-            .unwrap_or(d);
+            .or_else(|| unit(axis.cross(d)))?;
         let m = d * (1.0 - s * s).max(0.0).sqrt() - aside * s;
         net.all()
             .all(|n| n.dot(m) < -ROUNDING * n.length())
```

## 5106768729 solidcore/crates/solidcore-kernel/src/query/isocline/field.rs:737

** Minor** · **Functional Correctness** · **Quick win**

**Draft curves can miss a curve across a C0 patch break.**

`is_monotone` decides monotonicity from each patch's own derivative sign and never checks the jump in the normal at a shared break (`solidcore/crates/solidcore-kernel/src/query/isocline/field.rs:687-737`). Two patches can both fall while the angle function jumps back up at the break. The test then passes, and `crossings` in `solidcore/crates/solidcore-kernel/src/query/isocline/search.rs:489-519` takes one root per line. A second curve on that line is missed, with no unclear point reported.

Example: `z=(x+0.5)²` on `[-1,0]` and `z=(x-0.5)²` on `[0,1]`, extruded along y, with pull X and angle 0°. The curves are at `x=-0.5` and `x=0.5`. The sign change at `x=0` is not checked, so only one root is returned.

The trigger needs a single face whose spline has an interior C0 knot. Faces built by `create_faces_from_surface` are already split at C0 knots, but the single-face constructor `create_face_in_region_from_surface` (`solidcore/crates/solidcore-kernel/src/topology/brep/p8.rs:234-245`) does not split. `draft_curves` passes body faces through unchanged (`solidcore/crates/solidcore-ops/src/draft_curve.rs:71-92`). Whether an ordinary workflow produces such a face is not established.

Correction: split each search line at `breaks()` before the monotone test. Treat a break with a non-parallel normal jump as not monotone. Keep a `None` from `crossings` visible in the result rather than discarding it with `flatten()` at `search.rs:554-556`.

## 5106768730 solidcore/crates/solidcore-kernel/src/query/isocline/search.rs:331

** Minor** · **Functional Correctness** · **Quick win**

**Side curves can appear where the angle is never reached.**

For `S(x,y)=(x,y,1e-10*x)` over `[-1,1]²`, pull X, and angle 0°, the normal is about 1e-10 from the requested angle. The field proves the whole rectangle is `Below`, and `everywhere` is false. `sides` still accepts all four rectangle sides. The check at line 331 is sampled, and `1e-9` is an absolute threshold, so every sample passes. The accepted sides shrink the search and become boundary curves. The issue requires a face that never reaches the angle to produce no curve and leave the sketch unchanged.

Skip a side that `Field::side` proves has no zero, before the sampled check. A real tangency along a side keeps the current path, because a zero prevents that proof.

Suggested fix

```diff
             let [out, away] = if side == 0 {
                 others
             } else {
                 [others[1], others[0]]
             };
+            // a side that Field::side proves has no zero holds no curve
+            if self.field.side(&run.rect(range, [out, out])).is_some() {
+                continue;
+            }
             let mut farthest = 0.0_f64;
             let mut longest = 0.0_f64;
```

Step by step

1. The face has normal offset about 1e-10 from the angle on every side. (search.rs:313-331; field.rs:613-628)
2. **`sides` accepts each side because every sample is within `1e-9`, without consulting `Field::side`.** (search.rs:331)
3. The accepted side shrinks `inner` and is pushed as a side piece. (search.rs:337-363)
4. `part(inner)` finds no interior work, and the side chains are appended. (search.rs:284-294)

**Expected** — `Field::side` proves no zero, so no side curve and no inner shrink.

**From code** — The sampled threshold admits the side, and the field's proof is never checked on the side.

## 5106768738 solidcore/crates/solidcore-kernel/src/query/isocline/search.rs:630

** Minor** · **Functional Correctness** · **Heavy lift**

**Prove that the crossing box contains no additional component before removing it.**

Four sign changes on these three contours do not exclude a closed curve inside the smallest contour. After this check, the code creates four branches and removes the entire box from further search.

An isolated probe of the reviewed field/search source reproduced a silent omission. Over `[-1,1]²`, use pull X, angle 0°, and `S=(x,y,h)`, where:

```text
c = 0.73693359
X = x-c; Y = y-c
a = 0.001; r = 0.0002
h = 1000*Y*(X^4/4 - 2*a*X^3/3
             + (a² + (Y-a)² - r²)*X²/2)
```

Here, `h_x = 1000*X*Y*((X-a)²+(Y-a)²-r²)`. The exact answer includes two crossing branches and a separate closed branch. With exact, pre-decomposed quartic Bézier data, the search returned two chains, four branch pieces, and no unclear points. It omitted the small closed branch.

This is a narrow constructed case. The crossing box has a half-width of at most `0.004` times each whole parameter extent, so its full width is at most 0.8% of that extent.

Prove that the remaining box interior contains no component beyond the four branches, using monotonicity or another enclosure. Otherwise, report the place as unclear.

## 5106768742 solidcore/crates/solidcore-kernel/src/query/isocline/shape.rs:505

** Minor** · **Functional Correctness** · **Heavy lift**

**Certify the spline error over each full span.**

The spline is reported as within `tol` of the exact curve. The code checks that bound only at sample points. `Span::fits` tests five interior parameters per span with a bounded iterative foot solve at each one (`shape.rs:502-544`). Span refinement tests only the midpoint of the UV interpolation (`shape.rs:599-610`). After those checks, `spline` replaces the span ends and every join with mixed points and tangents (`shape.rs:895-920`). `Part::make` then returns the spline without another measurement (`shape.rs:825-831`). The code therefore accepts a curve whose error between samples, or after the joins, is not bounded. This review does not show a curve that exceeds `tol`.

Solidcore requires a bound to be enclosed, not sampled. A sample check "proves nothing." Replace these sample checks with an interval or Bernstein enclosure of the distance over each span. The enclosure must include rounding and the join adjustments. If the enclosure cannot meet `tol`, refine the span or return a typed refusal. Do not widen `tol`.
