STEP import: read solids given as blocks, cylinders, Boolean trees and swept profiles

### What are you trying to do

Not every STEP file holds a finished shape with faces and edges. Some describe a solid by how it is made: a block minus a cylinder, a profile moved along a line, a disk swept along a curve for a wire or a pipe. Such files come from calculation tools, plant design and scripts.

**What happens today.** I wrote small files by hand and read them with `main` at [`47d91ba1d8`](https://github.com/tangency-labs/solidcraft/commit/47d91ba1d84e0b78e2f288ce1e6621805e85f92a):

| In the file | Result |
|---|---|
| Only a block minus a cylinder, as a Boolean tree | refused: "no bodies (the file has no solids)" |
| Only a wire as a disk swept along a line | refused with the same text |
| A normal box, and the Boolean tree beside it | the box comes in. **Nothing says that the second solid is missing** |

The text is wrong for the user. The file does have a solid, SolidCraft just can't read this kind.

### What the schema has

Edition 1 already has 42 such records, Edition 2 has 66. There is no practice of the forums for them, and the public coverage tables have no row for them. So this is about reading, and about never losing them silently.

| Kind | Records | SolidCraft has |
|---|---|---|
| Simple solids | `block`, `right_circular_cylinder`, `right_circular_cone`, `sphere`, `torus`, `right_angular_wedge` | all as features or by simple steps |
| Swept solids | `extruded_area_solid`, `revolved_area_solid`, `swept_disk_solid`, `surface_curve_swept_area_solid` | extrude, revolve, pipe, sweep |
| Combinations | `boolean_result`, `csg_solid`, `solid_replica`, `half_space_solid`, `boxed_half_space` | Boolean operations, split |
| Rare solids | `ellipsoid`, `eccentric_cone`, `faceted_primitive`, `tetrahedron`, `convex_hexahedron`, `cyclide_segment_solid`, … | partly |
| Volumes for analysis | `b_spline_volume` and about 20 more | nothing, only name them |

Refused today by name, and in the same situation: locally refined spline surfaces, `curve_bounded_surface`, `rectangular_composite_surface`.

### How you imagine it working

1. **Name them.** "Not used: 1 solid given as a Boolean tree" instead of silence. This is a group in the message of #39233.
2. **Build the simple ones.** Block, cylinder, cone, sphere, torus, extrusion, revolution and swept disk come in as exact bodies with name, colour and placement.
3. **Build the combinations.** Join, cut and intersect with the Boolean operations that exist. If one step fails, the whole solid is refused with the reason. A half-built shape never comes in.
4. The result is a plain body like any other import. It doesn't become a list of features. #37825 covers that wish.

Depth and number of steps are limited, because a small file can describe a very deep tree. A tree that contains itself is refused.

### Acceptance tests

Volumes from the formulas, compared with the measured body:

- [ ] `block` 10 × 20 × 30 mm: 6000 mm³.
- [ ] `right_circular_cylinder` with a radius of 5 mm and a height of 20 mm: 500π mm³.
- [ ] The block minus this cylinder, placed inside: 6000 − 500π mm³.
- [ ] `swept_disk_solid` with 2 mm radius along a straight line of 50 mm: 200π mm³. With an inner radius of 1 mm: 150π mm³.
- [ ] An extrusion along a slanted direction has the right volume and position.
- [ ] A cut with a half space removes the right side, also with the side flag reversed.
- [ ] The same files in inches give the same bodies.
- [ ] A Boolean tree next to a normal body: the body comes in, and the tree is built or named.
- [ ] A tree that refers to itself, and one with 100,000 steps, end with a clear message.

### Small PRs, in this order

1. Name all these records, also when nothing else is in the file. It can start now.
2. The simple solids.
3. Extruded, revolved and swept disk solids.
4. Boolean trees, copies and half spaces.
5. Refused surfaces: one message per kind with a count, and then the bounded surfaces.

Since SolidCraft is to move to the kernel scx, steps 2 to 4 are better done there. Step 1 is useful here in any case.

**Question for the maintainers**

Is it fine to do only step 1 in SolidCraft and the building in scx? I recommend this, so nothing is written twice.

### Related work

#13736 (index), #39233 (message about unused records), #35301 and #14122 (curves), #37825 (features from an imported shape).
