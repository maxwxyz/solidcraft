**Concept: cut, combine and correct a mesh, and get a mesh back**

Covers this issue, #37831 (Join, Cut, Intersect and Mirror with Join), #37829 (triangle groups in Convert Mesh) and #37830 (smoothing a region). All four need the same two pieces, so they are planned together.

### The problem

An imported mesh can be moved, measured, reduced and exported. For anything else it must become a solid first. That fails for open scans, and it changes parts the user didn't touch.

### What works today

Tested in SolidCraft 0.71.0 on macOS 27.3. I used the plate mesh from this issue (3,792 triangles) and the two 10 mm cubes from #37831.

| Action on mesh bodies | Result |
|---|---|
| Split Body with a plane | refused: "split needs a solid body" |
| Combine: Join, Cut, Intersect | refused |
| Mirror with New Body | works, 2 × 1,000 mm³ |
| Mirror with Join | refused |
| Convert both cubes, then Combine | 1,680, 680 and 320 mm³, but as solids |
| Reduce Mesh to 500 triangles | works, the source stays |

Useful code at `b294063`:

- [`FeatureKind::MeshReduce`](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/crates/doc/src/document.rs#L4795) saves only the source and the settings. The triangles are worked out on each rebuild.
- [`mesh_reduce/collision.rs`](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/solidcore/crates/solidcore-faceted/src/mesh_reduce/collision.rs) has a search tree for triangles and careful intersection tests.
- [`triangulate_planar`](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/solidcore/crates/solidcore-tess/src/lib.rs#L145) fills flat loops and keeps their holes.
- [`difference::subtract`](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/solidcore/crates/solidcore-faceted/src/faceted_exchange/difference.rs#L309) already subtracts one mesh from another. It works with a tolerance and returns loose facets that the caller has to sew. I found no caller outside its own tests.
- [`faceted_boolean`](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/crates/kernel-solidcore/src/polybool.rs#L32) cuts a solid with a mesh and returns a solid. It can't take two meshes.

### The two shared pieces

**1. A mesh result is a feature like Reduce Mesh.** It saves the source body and the settings. Undo, suppress and edit work as usual. The source stays by default. The **Replace source mesh** option from #35562 can apply here too.

**2. A mesh region is a saved set of source triangles.**

```rust
struct MeshRegion {
    body: BodyName,
    digest: String,             // of the source points and triangles
    triangles: Vec<[u32; 2]>,   // ranges of triangle numbers
}
```

If the source mesh changes, the digest no longer fits. The feature then fails with "The mesh changed. Select the region again." It never moves on to other triangles by itself.

A mesh body's triangles are its exact shape. So cutting them doesn't break the rule that model decisions use exact geometry. Display meshes of solids are never used here.

### Commands

| Command | Input | Output |
|---|---|---|
| `mesh.cut` | `body`, `plane`, `keep` (`positive`, `negative`, `both`), `cap?` | bodies, triangle counts, cut loops, open chains |
| `mesh.combine` | `target`, `tools`, `operation`, `keep_tools?` | body, volume, separate parts |
| `mesh.region` (read-only) | `body`, `seed`, `grow_by` (`connected`, `crease`, `surface`), limits | region, area, fitted surface, largest deviation |
| `mesh.convert` with `groups?` | `[{region, as}]`, for example `cylinder` or `facets` | as today |
| `mesh.smooth` | `region`, `max_displacement`, `locked?` | moved corners, worst displacement |

### Cutting with a plane

- Each corner is above, below or exactly on the plane. "On" needs its own case. In a quick trial I counted it as "below". The outer loops of the two plate halves then had 42 and 40 points.
- A crossed edge gets one new point, used by both triangles. So no cracks appear.
- Triangles that don't touch the plane stay as they are.
- Caps are optional and only fill closed loops of the new cut. An open chain stays open and is reported.

### Join, Cut and Intersect

1. Find the triangle pairs that cross.
2. Split them along the crossing lines.
3. Decide for each piece whether it lies inside the other mesh, by its winding number.
4. Keep the pieces that the operation needs.

This is the order used in [Mesh Arrangements for Solid Geometry](https://www.cs.columbia.edu/cg/mesh-arrangements) (Zhou et al., 2016). Signs are decided exactly. Only the coordinates of new points are rounded.

Faces that lie on each other need a fixed rule. Join removes two that face each other, so a mirrored cube loses the wall in the middle. Mirror with Join calls the same function.

Both meshes must be closed. If one isn't, the error names the first open edge. Nothing is repaired silently.

### Groups in Convert Mesh

[`Painted.groups`](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/crates/feature-mesh-fit/src/untessellator/paint.rs#L433) already lists which triangles form each face. User choices can change these groups before the solid is built. The mirrored library in `untessellator/` stays untouched. A forced type keeps its measured deviation in the report, also when it is large.

### Smoothing a region

The border of the region, sharp creases and chosen loops are locked. No corner moves further than the limit. If the limit stops a corner, the report says so. Changing the triangles themselves comes later, with the split, collapse, flip and slide steps from [Botsch and Kobbelt](https://cg.cs.tu-dortmund.de/publications/2004-remeshing.pdf).

### Saved format

One file in `format/pending/` per new feature. `groups` is left out when it's empty, so existing conversions rebuild as before. Older releases show their usual warning for features they don't know.

### Limits

- `mesh.cut`: up to the 20 million triangles the kernel allows.
- `mesh.combine`: 200,000 triangles per body at first, as in Convert Mesh. Raise it after measuring.
- Work can be cancelled. Broken numbers, wrong indices and too much memory give an error, never a partial mesh.

### Considered and not proposed

- **Convert, combine, tessellate again.** It needs closed meshes and rebuilds every triangle.
- **Extending `difference::subtract`.** Its result depends on a tolerance. I'd replace it, so that only one mesh subtraction is left.
- **Letting Split Body and Combine accept meshes.** #37831 asks that Combine keeps its meaning for solids. The refusals should name the new commands.

### Tests

| Case | Expected |
|---|---|
| Plate mesh (9,298.476 mm³) cut at Z = 5 with caps | 4,649.234 + 4,649.241 mm³, bore open, two loops per side |
| Plane exactly through corners | no zero-area triangles, equal loops on both sides |
| Two cubes: Join, Cut, Intersect | 1,680, 680 and 320 mm³ |
| 4 mm cube inside a 10 mm cube, Cut | 936 mm³ with a cavity |
| Two equal cubes, Cut | "nothing is left", not a failure |
| Mirror with Join at X = 0 and X = 2 | 2,000 and 1,600 mm³, one closed mesh each |
| Plate bore kept as facets | the other seven faces stay the same |
| Flat 1 mm grid, one corner raised 0.2 mm, limit 0.1 mm | the bump shrinks from 0.2 to no less than 0.1 mm³, limit reported |

### Small PRs, in order

1. `mesh.cut` with open edges. This is the smallest useful step.
2. Caps.
3. `mesh.region`, and a read-only list of the groups Convert Mesh finds.
4. `groups` in `mesh.convert`.
5. `mesh.combine`, then Mirror with Join.
6. `mesh.smooth`, later local remeshing.

In the app, the commands sit in **Surface › Mesh** and in the menu of a mesh body. They use the normal tool form with a preview.

### Questions for the maintainers

1. **Is `difference::subtract` kept for a planned use?** If not, I recommend replacing it in step 5.
2. **May the kernel interface get one new entry for mesh editing (cut, combine, smooth)?** I recommend one entry, next to `MeshFit`.
3. **New commands or wider Split Body and Combine?** I recommend new commands.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

