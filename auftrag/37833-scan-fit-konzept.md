**Concept: every fit to a scan keeps its evidence, shows what a relation costs and says when the data is too weak**

Covers this issue and #37836 (suggested regions). It builds on #26243 (fit one region) and gives #36509 (scan mesh against CAD) a small first step. Formal tolerance decisions stay in #36630.

### The problem

A fit always returns a number. The number doesn't show which points were used or what a shared axis changed. It also doesn't show whether the scan covers enough of the bore.

### What works today

Tested in SolidCraft 0.71.0 on macOS 27.3 with the 57 points from this issue.

| Step | Result |
|---|---|
| `pointcloud.deviation` against a ⌀6.06 bore | 57 of 57 points within 0.03 mm, largest 0.010 mm |
| Same against ⌀6.00 | 33 of 57, largest 0.040 mm |
| `scan.align` with a plane from points | reports RMS and largest distance of the plane |
| Fit a cylinder to points | no command |
| Measure a scan mesh with `pointcloud.deviation` | refused, only point clouds are accepted |

In the code at `b294063`:

- solidcore fits [planes](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/solidcore/crates/solidcore-kernel/src/geom/geom_utility/p2.rs#L1004), lines and [flat circles](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/solidcore/crates/cad-geom/src/plate_layout.rs#L139) to points. I found no cylinder, cone or sphere fit for bare points.
- The fits in [`feature-mesh-fit`](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/crates/feature-mesh-fit/src/untessellator/fit.rs) need mesh triangles.
- A [point cloud](https://github.com/tangency-labs/solidcraft/blob/b294063f26b7ab30f7e0ca9e6365f7a8d9397359/crates/doc/src/point_cloud.rs#L39) is not in the timeline, and a reload replaces its points. #29881 adds painting a selection, but doesn't save it.

### Why the RMS value alone is not enough

I worked these out for the two seats from this issue. Both rings are complete, with radii 3.02 and 3.04 mm.

| Model | RMS (mm) | Largest (mm) |
|---|---:|---:|
| Each seat with its own radius | 0 | 0 |
| One shared radius, 3.03 mm | 0.010 | 0.010 |
| Nominal radius, 3.00 mm | 0.032 | 0.040 |
| Slight cone, half angle 0.191° | 0 | 0 |
| Second seat moved 0.05 mm, one shared axis | 0.018 | 0.025 |

The cone explains the points as well as two separate radii. A user should see that before choosing.

The covered angle matters even more. This is how far the radius can scatter with 24 points, as a multiple of the point noise:

| Covered angle | 360° | 180° | 90° | 60° | 30° |
|---|---:|---:|---:|---:|---:|
| Scatter of the radius | 0.2 | 0.4 | 1.9 | 4.5 | 18 |

The values are one standard deviation. With 0.02 mm noise, a 30° arc leaves the radius uncertain by about 0.37 mm. Its RMS still looks good.

### Proposed behaviour

**Evidence is saved with the fit.**

```rust
struct ScanEvidence {
    cloud: ObjectId,
    digest: String,           // of the points the cloud had
    used: Vec<[u32; 2]>,      // ranges of point numbers
    excluded: Vec<[u32; 2]>,  // left out by the user
}
```

For a mesh, the same record points to a mesh region (see the [mesh concept](https://github.com/tangency-labs/solidcraft/issues/37755#issuecomment-8033448987)).

**One report for every fit.** It has the fitted values, points used and excluded, RMS, largest distance and the worst points. It also has the covered angle and length, and the scatter above. A better or equal other shape is listed as an alternative.

**A plain verdict.** `good`, `weak` or `undetermined`, always with the reason. Example: "weak: only 30° of the circle was measured".

**Relations show their cost.** Start with one plane and cylinders square to it on a shared axis. An equal radius can be added. The report shows each region before and after the relation. If two relations contradict each other, both are named.

**Nominal values stand beside measured ones.** The user types 6.00 and sees that 24 points leave the 0.03 mm band. Nothing is rounded and no point is dropped automatically.

**Apply creates normal geometry.** That is a construction plane and axis, or a sketch with a Hole. The feature saves its numbers. So a rebuild never reads the cloud. After a reload the digest differs. The fit keeps its values and shows "Fitted to an earlier scan". Refit is a separate step.

### Suggested regions (#37836)

Suggestions only fill the same evidence record. The user accepts, splits, merges or rejects them.

[Efficient RANSAC](https://diglib.eg.org/handle/10.2312/CGF.v26i2pp214-226) (Schnabel et al., 2007) finds planes, spheres, cylinders, cones and tori in millions of points. I would sort the points first and fix the random start. Then the same scan gives the same answer, in any row order.

The example in #37836 shows why a third group is needed. 24 of its 96 wall points lie at Z = 0, so they also fit the plane exactly. By distance alone, the honest result is 72 wall points, 96 plane points and **24 that fit both**. Neighbours and normals may settle them. If not, they stay marked.

### Commands

| Command | Input | Output | Changes the design |
|---|---|---|---|
| `scan.fit` | `cloud`, `regions: [{name, points, shape}]`, `relations?`, `nominal?` | a report per region, cost per relation | no |
| `scan.fit_apply` | the same, plus `create` | plane and axis, or sketch and hole | yes, one undo step |
| `scan.suggest_regions` | `cloud`, `shapes`, `tolerance`, `min_points` | regions, points that fit several, points left over | no |
| `pointcloud.deviation` with `mesh` instead of `cloud` | a mesh body as the measured side | as today, sampled at its corners | no |

`points` takes numbers or a box, so it works without the window. In the app, the painted selection from #29881 is handed over.

The last row is the first step for #36509. It keeps today's exact distance to the CAD faces and only adds a second source of points.

### Where the code goes

The fits are maths on plain numbers, so they belong in solidcore's open maths crates. They minimise true distances, like the [NIST reference algorithms](https://www.nist.gov/publications/least-squares-fitting-algorithms-nist-algorithm-testing-system). Which relations to offer is the feature's choice. [Constrained fitting](https://eprints.sztaki.hu/2967/) (Benkő et al., 2002) covers the general case with many conflicting relations. A short fixed list is enough here.

### Saved format and limits

- One pending format file for the fit feature. Older designs don't change.
- At first up to 32 regions and 2 million points per fit, the limit `pointcloud.deviation` has. A thinned cloud is named in the report.
- Fits run outside the window thread and can be cancelled.

### Considered and not proposed

- **Snapping to round sizes.** It hides that a whole ring is out of tolerance.
- **Removing outliers automatically.** The report lists them, and the user decides.
- **Refitting on each rebuild.** A reload would then move finished geometry.

### Tests

- Both tables above, with the listed values.
- The same points shuffled, moved and rotated give the same sizes.
- A 30° arc is `weak`, however small its RMS is.
- A cloud reload keeps the geometry and marks the fit.
- Regions from #37836: 72, 96 and 24 without normals.
- #36509: its triangle gives −0.25, 0 and +0.25 mm, and one of three points within 0.10 mm.

### Small PRs, in order

1. `pointcloud.deviation` for a mesh body (#36509). It depends on nothing else.
2. Cylinder fit with report in solidcore.
3. `scan.fit` for one plane or cylinder. This is also the first part of #26243.
4. Shared axis, square to a plane, equal radius, nominal value.
5. `scan.fit_apply` with saved evidence.
6. `scan.suggest_regions`.

### Questions for the maintainers

1. **Should a fit freeze its values when the scan is reloaded?** I recommend yes.
2. **Which crate gets the point fits?** I recommend the open maths crate that `cad-geom` folds into. The mesh fitter could use them there later.
3. **Is `weak` a warning or a refusal in `scan.fit_apply`?** I recommend a warning that stays on the feature.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

