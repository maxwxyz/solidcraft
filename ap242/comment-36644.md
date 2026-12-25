**The shapes this concept leaves out: curves, scans, curved triangles and construction geometry**

The concept covers a mesh and an exact shape of one part. These kinds are named as "not covered" there, or not at all. Most are in the schema since Edition 1 or 2.

| Kind | Typical source | Records | Today |
|---|---|---|---|
| Free curves, 3D sketches, wireframes | centre lines, cable paths, trim curves | `geometric_curve_set`, `geometric_set`, wireframe models | counted in a message, not usable |
| Trimmed surfaces without a shell | old surface models | `rectangular_trimmed_surface`, `curve_bounded_surface` in a `geometric_set` | dropped or refused |
| Shapes made of loose faces | tools that export surfaces | `face_based_surface_model` | refused: "the file has no solids" |
| Planes, axes and points for reference | datum planes, coordinate systems | `constructive_geometry_representation` | dropped without a message |
| Point clouds, with normals or colours | 3D scanners | `point_cloud_dataset` and 10 more, since Edition 2 | dropped without a message |
| Curved triangles | meshes with few, smooth triangles | `cubic_bezier_triangulated_face`, `cubic_bezier_tessellated_edge` | refused, the message names the record |
| Exact and mesh faces in one solid | repaired scans | Edition 4: tessellated and hybrid B-rep, 14 records | refused by name |

A practice exists only for reference geometry: [Supplemental Geometry 1.3](https://www.mbx-if.org/home/wp-content/uploads/2025/09/rec_prac_suppl_geo_v13.pdf). It also explains how a single curve is attached to a part. For scans, curved triangles and the mesh kinds of Edition 4 I found none.

The last column comes from small files written by hand, read with `main` at `47d91ba1d8`. The rows on free curves, trimmed surfaces and mixed solids are read in the source, not run.

### Proposed behaviour

| In the file | SolidCraft makes |
|---|---|
| Free curves | One **3D sketch** per set, fixed, with name and colour. Lines, arcs and splines stay exact |
| Trimmed surfaces, loose faces | A surface body, or several |
| Reference planes, axes, points | Construction planes, axes and points in the component. They never count as bodies and have no mass |
| A point cloud | A point cloud like the ones from `pointcloud.insert`, placed with the part |
| Curved triangles | A mesh body. Each triangle is split until it is within a stated distance of its curved form. The reply gives this distance |
| A solid with exact and mesh faces | A mesh body for now, with a message |

**Export.** An option writes sketch curves, construction planes, axes and points. Without it the file is the same as today. The option belongs next to `geometry` from the concept above, and what it leaves out is listed (#39234).

### Acceptance tests

- [ ] A line of 50 mm and an arc with a radius of 10 mm over 90° come in as one 3D sketch with a total length of 50 + 5π mm.
- [ ] A box with a reference plane gives one body with the volume of the box, and one construction plane.
- [ ] A cloud of 4 points next to a cube: one body and one point cloud with the right 4 coordinates, in millimetres and in inches.
- [ ] A curved triangle on a sphere with a radius of 10 mm is within the stated distance at 100 points.
- [ ] A part that has only a point cloud imports without an error.
- [ ] Planes and curves go out and come back in the same place, also for a part that is placed twice.
- [ ] A cloud with 10 million points doesn't block the window. A limit is named in the message.

### Small PRs, in this order

1. Name clouds, planes and loose faces when they are skipped (#39233).
2. Reference planes, axes and points on import, then on export.
3. Free curves as a 3D sketch. #35301 already counts them.
4. Point clouds.
5. Loose faces and trimmed surfaces.
6. Curved triangles and the mesh kinds of Edition 4.

Reading steps 2, 3 and 5 is partly under way for the kernel scx (scx 427, open PRs #494 and #527 there). I would not write the readers twice.

**Questions for the maintainers**

1. **Should a STEP file with curves bring in a 3D sketch by itself?** I recommend yes for curves alone, and an option for curves beside a solid. Some files have thousands of help lines.
2. **Is a distance of 0.01 mm a good start for curved triangles?** I recommend it, with the same `quality` words as the other meshes.
