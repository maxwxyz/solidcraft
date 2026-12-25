**A plain word for every area of AP242, so that nothing falls under "other"**

I went through all 2417 record types of Editions 1 to 4 and sorted them into areas. Below is a word for each area that carries meaning for a user. With it, "other" is only needed for records that aren't in AP242.

| Shown in the message | Counted by (examples) | Issue that will use it |
|---|---|---|
| **Shape** | | |
| free curves, wireframes | `geometric_curve_set`, wireframe models | #35301, #36644 |
| surfaces without a body | `face_based_surface_model`, trimmed surfaces in a `geometric_set` | #36644 |
| constructed solids | `csg_solid`, `extruded_area_solid`, `swept_disk_solid` | {{new-step-constructed-solids}} |
| point clouds | `point_cloud_dataset` | #36644 |
| curved triangles | `cubic_bezier_triangulated_face` | #36644 |
| reference planes, axes and points | `constructive_geometry_representation` | #37224, #36644 |
| other states of a part | shapes marked as alternative | {{new-step-part-states}} |
| quality reports | `data_quality_inspection_result`, `data_equivalence_inspection_result` | #36633 |
| stated mass or inertia | `moments_of_inertia_representation` | #24248 |
| **Structure and data** | | |
| parts in other files | `applied_external_identification_assignment` with a document | #36635 |
| documents | `document`, `document_file` | #36635 |
| spare parts, raw parts, quantities | `alternate_product_relationship`, `make_from_usage_option`, `quantified_assembly_component_usage` | #36635 |
| configurations and validity | `configuration_item`, `effectivity` | #36635 |
| breakdowns and interfaces | breakdown elements, `interface_connector_occurrence` | #36635 |
| approvals, contracts, changes | `approval`, `contract`, `change_request` | #24799 |
| **handling rules** | `security_classification`, `information_usage_right` | {{new-step-handling-notices}} |
| properties | `general_property` | #36637 |
| standard part classes, groups | `class`, `group` | #36637 |
| **PMI** | | |
| tolerances, datums, dimensions | when `pmi` isn't set, see below | #36561 |
| surface texture, hardness | `surface_texture_representation`, `hardness_representation` | #36560 |
| joints and bonds between parts | `assembly_joint`, `assembly_bond_definition` | #23752 |
| notes and tables | `structured_text_representation`, `default_tolerance_table` | #36559, #36553 |
| drawn annotations | `annotation_occurrence` and its kinds | #36564 |
| saved views and sections | `camera_model_d3`, clipping kinds | #36564 |
| drawing sheets | `drawing_revision`, `drawing_sheet_revision` | no issue, name only |
| colours of single placements | `context_dependent_over_riding_styled_item` | {{new-step-appearance}} |
| **Design and making** | | |
| sketches and parameters | `neutral_sketch_representation`, constraints, `variational_parameter` | #36634 |
| construction steps | `procedural_shape_representation_sequence` and solid features | #36634 |
| holes and other features | hole kinds, `pocket`, `slot`, … | #36642 |
| joints and movement | `kinematic_pair` kinds, paths | #36636 |
| assembly constraints | `coaxial_assembly_constraint`, … | #36636 |
| plies and laminates | `ply_laminate_table`, `limited_length_area_indicator` | #36640 |
| wire harness | harness and cable records | #36639 |
| additive setup | build plate, build direction | #36641 |
| process plans and tasks | `process_plan`, `task_method` | #36642 |
| requirements and evidence | `requirement_assignment`, `verification` | #36643 |
| serial numbers, lots, states | `product_as_planned`, `state_observed` | #36643 |
| risks, people and qualifications | `risk`, `person_type`, `experience` | #36643, name only |
| **File** | | |
| signature, anchors, references | sections of the file, no records | {{new-step-handling-notices}} |

The full list of names with their area is generated from the free schema. It can go into the repository with the coverage table in {{new-step-coverage-table}}.

### Four rules from real cases

1. **PMI without `pmi: true`.** Today a file with 60 tolerances comes in without a word when the option is off. The message should say: "The file has 60 tolerances and 20 dimensions. They were not read, because the option is off." The caller can't know otherwise.
2. **Don't skip by the end of the name.** Leaving out all names that end in `_relationship` or `_assignment` hides real content. `alternate_product_relationship` is a spare part, `requirement_assignment` a requirement. The list of helper records should be explicit.
3. **Count what a person would count.** One hinge is about ten records. Count the pair and not its frames. One ply table is one entry with its number of plies.
4. **A known record can still be unused.** A `styled_item` is read, but the colour of a single placement is dropped. So "used" belongs to each record, not to its name.

### Acceptance tests to add

- [ ] One hand-written file with one entry of each row gives each row once. The test fails if a row of the table has no entry in the file.
- [ ] A file with tolerances and `pmi` off gives their counts and the hint.
- [ ] A file with one spare part relation gives one spare part.
- [ ] A record name that isn't in AP242 is listed under "other", with its name.

The rows for tolerances should share their code with #38945, so a tolerance isn't counted by both.
