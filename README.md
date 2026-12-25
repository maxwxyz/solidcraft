# Small STEP files for AP242 import

Written by hand for issues about STEP import in SolidCraft and scx. None of them comes from another program. They may be used as test files under the licence of this repository. They were not checked with a schema checker.

| File | What it holds |
|---|---|
| `00_control_assembly.stp` | an ordinary assembly with two placed plates |
| `01_root_with_documents.stp` | the same, with a document attached to the top part |
| `02_specified_higher_usage.stp` | a plate two levels deep, and a record that names it from the top |
| `03_quantified_usage.stp` | one usage of a screw with the quantity 4 |
| `06_csg_only.stp`, `07_csg_beside_brep.stp` | a block minus a cylinder, alone and beside a normal box |
| `08_swept_disk_only.stp` | a wire as a disk swept along a line |
| `09_point_cloud_beside_brep.stp` | a box and a point cloud |
| `10_construction_plane.stp` | a box and a reference plane |
| `11_anchor_signature.stp` | a plate in a file with anchor and signature sections |
| `12_face_based_surface.stp` | a shape of loose faces |
| `13_overriding_colour.stp` | a red box with a blue style that overrides the red |
| `14_rights_beside_brep.stp` | a plate with a security class and a usage right |
| `15_tessellated_solid.stp`, `16_curved_triangles.stp` | a tetrahedron with flat and with curved triangles |
| `17_states_by_practice.stp` | one part in two states, folded and flat |
| `19_quality_report.stp` | a box with a failed check in a quality report |
| `20_colour_of_one_placement.stp` | two equal plates, one with a colour of its own |

`ap242-record-types.txt` lists the record types of AP242 Editions 1 to 4 with their first and last edition and an area. It has names only.
