**A use case for planned and designed structures exists. Two more kinds need at least a name**

### Designed and planned

The concept says that no practice covers this area. For requirements that is right. For the difference between "as designed" and "as planned" there is a published use case: [As-Designed and As-Planned 1.0](https://www.mbx-if.org/home/wp-content/uploads/2025/02/PDM-IF_Use_case_As-Designed_As-Planned_v1.0.pdf). It is for the XML form. The design has one tree, the factory another one, and the file links both.

For SolidCraft that means: **one file can hold the same parts twice, in two trees.** The import should take the designed structure and name the other. Taking both would double the mass. The use case leaves "as built" out.

### Observations and states

Edition 2 has records for real items and their state. Edition 4 adds `observation`. A user would see: serial number 0042, bore measured, slightly too large, accepted. That is close to the concept's table and needs two more columns:

| Column | From |
|---|---|
| State (as stated, predicted or observed) | `state_observed`, `state_predicted` |
| Observation, with date and person only when asked for | `observation` |

### Risk, experience and roles

Edition 4 adds 74 records for risks, experience, qualifications and types of persons. They come from the modules for support and training. SolidCraft has no use for them, and I propose none.

- Import: one line, "Not used: 2 risk assessments, 3 records about persons and qualifications".
- **Privacy:** the names of persons are not in the message. The details show counts and record names.
- Keeping and writing back is a case for #39239, and only if the user agrees. A supplier's risk assessment shouldn't travel on by accident.

### Acceptance tests

- [ ] A file with a designed and a planned structure of the same three parts gives three parts and names the second structure.
- [ ] One serial number with an observed state shows the state in the table.
- [ ] Two risk records and one person type give one line and no personal name.

**Small PRs:** names first (#39233), then the designed structure when the XML reader (#39705) has landed.

**Question for the maintainers:** which tree should come in if a file has only a planned structure? I recommend that one, with a message that it is not the designed structure.
