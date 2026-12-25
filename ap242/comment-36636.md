**Two things to add: assembly constraints and saved positions**

### Assembly constraints

STEP has two ways to say how parts belong together. The concept covers joints. The second way is a list of conditions between faces: flush, at a distance, on one axis, at an angle. There are 13 such records in Edition 1 and 19 since Edition 2.

| Condition in the file | Record | Nearest thing in SolidCraft |
|---|---|---|
| Two faces touch | `incidence_assembly_constraint` | Planar joint |
| Two axes in line | `coaxial_assembly_constraint` | Cylindrical joint |
| Faces parallel, with or without a distance | `parallel_assembly_constraint`, `…_with_dimension`, `surface_distance_assembly_constraint_with_dimension` | Parallel relation or a limit |
| Angle between faces | `angle_assembly_constraint_with_dimension` | Angle relation |
| Square, tangent | `perpendicular_assembly_constraint`, `tangent_assembly_constraint` | Perpendicular relation. Line on plane for a cylinder that touches a plane |
| Part is fixed | `fixed_constituent_assembly_constraint` | Grounded component |
| Parts belong together, with a material between them | `mated_part_relationship`, `mating_material` | none |

No public practice covers them. The PDM forum has a [use case for mating with fasteners](https://www.mbx-if.org/home/wp-content/uploads/2026/08/PDM-IF_Use_case_Fasteners-V1.1.pdf), but it uses another file that describes the mating. So:

1. Name them on import: "Not used: 6 assembly constraints between 4 parts".
2. List them with parts, faces, kind and value.
3. **Check, don't solve.** The parts already have positions. SolidCraft can measure whether two faces really touch or have the stated distance, and mark the ones that don't.
4. Creating joints from them stays a suggestion by the user's choice, like for mechanisms.

### Saved positions

SolidCraft has motion studies, named drives and exploded views. The XML form has `MechanismState` for "door open" and "door closed", and [Kinematics 1.3](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_ap242xml_kinematics_v1.3.pdf) describes paths in chapter 5. The concept only reads the start position.

- Read: list the states with their joint values. Choosing one moves the joints there, once joints come in.
- Write: one state per saved position. A motion study goes out as a path with points later.

### Acceptance tests

- [ ] Two blocks with "faces touch" and a gap of 0: listed and marked as fulfilled. With a gap of 0.5 mm in the file: marked as not fulfilled, with the value.
- [ ] A shaft and a bore on one axis, with an offset of 0.1 mm: not fulfilled.
- [ ] The import never moves a part because of a constraint.
- [ ] A hinge with the states 0° and 75° lists both.

### Small PRs

1. Name constraints and states (#39233). 2. List constraints with parts and values. 3. Measure them. 4. States together with step 2 of the concept.

**Question for the maintainers:** is a list of supplied constraints with "fulfilled" or "not fulfilled" useful without creating joints? I recommend yes. It finds an assembly that was moved after it was constrained.
