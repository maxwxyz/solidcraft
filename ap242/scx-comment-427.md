**Kinds that the report doesn't name yet**

The report of what was not used has 18 groups. I compared them with all record types of the free AP242 schemas. For these areas a user would want a word, and they have no group:

| Area | Records | Example |
|---|---|---|
| Point clouds and scans | 11 | `POINT_CLOUD_DATASET` |
| Quality and comparison reports on a shape | 358 | `DATA_QUALITY_INSPECTION_RESULT` |
| Assembly constraints | 19 | `COAXIAL_ASSEMBLY_CONSTRAINT` |
| Joints and bonds between parts | 4 | `ASSEMBLY_JOINT` |
| Sketches, parameters, construction steps | 122 | `NEUTRAL_SKETCH_REPRESENTATION`, `VARIATIONAL_PARAMETER` |
| Wire harness | 30 | `HARNESS_SEGMENT` |
| Additive setup | 5 | `ADDITIVE_MANUFACTURING_SETUP` |
| Process plans, tasks | 53 | `PROCESS_PLAN`, `TASK_METHOD` |
| Requirements, evidence | 21 | `REQUIREMENT_ASSIGNMENT` |
| Real parts, states, observations | 28 | `PRODUCT_AS_PLANNED`, `STATE_OBSERVED` |
| Breakdowns, interfaces | 39 | `INTERFACE_CONNECTOR_OCCURRENCE` |
| Classes and collections | 38 | `EXTERNALLY_DEFINED_CLASS` |
| Usage rights, retention, rules | 39 | `INFORMATION_USAGE_RIGHT` |
| Risk, experience, types of persons | 74 | `RISK_LEVEL` |
| Areas with a special rule for plies | 39 | `NO_SPLICE_AREA` |
| Surface texture and hardness as data | 2 | `HARDNESS_REPRESENTATION` |
| Stated moments of inertia | 1 | `MOMENTS_OF_INERTIA_REPRESENTATION` |

Some of these are listed today by their entity name, because the table has no group for them. That is not silent, but a user can't read it. Others end in `_ASSIGNMENT` or `_RELATIONSHIP` and aren't listed at all.

**Three more silent cases** that a list of names can't find, because the record itself is known:

1. The colour of a single placement (`CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM`).
2. Which items a `GROUP` holds. Only the group is named.
3. A property without a `GENERAL_PROPERTY`.

**Proposed, as one small pull request:** add the groups, and replace the rule on name endings by a list of helper records. A test reads a list of all 2417 names and checks that each is used, in a group or a helper. Then a new edition can't bring a silent kind.

The same words for the user are proposed in [SolidCraft 39233](https://github.com/tangency-labs/solidcraft/issues/39233). Handing over the records themselves is in {{scx-new-unused-records}}.

Point clouds belong to this issue too, I think: `POINT_CLOUD_DATASET` has nothing but a list of points, with normals or colours in two more kinds. Reading it is close to `TESSELLATED_POINT_SET`, which scx reads already.
