**Holes: other programs test this already. Plus features by name, and the task records of Edition 4**

### Holes

The concept says that no practice covers hole records. A public one is still missing. But the forum has tested holes with their own test cases in the [test rounds](https://www.mbx-if.org/home/cax/testrounds/) 54 to 57, and lists a member draft on hole information from 2021. NIST has [public test models](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0) with holes from 2024. So question 1 of the concept has an answer: the record is worth writing, because there are partners to test with. It stays an extra next to the dimension on the face.

Two details for the reader:

- Edition 2 has simple, counterbore, countersink, counterdrill and spotface holes, each with an own record for the placement in an assembly. Edition 3 adds the `basic_round_hole`. Edition 4 adds a condition for the bottom of the hole.
- In Edition 1 a hole is a general `round_hole`. A file can have both kinds.

### Other features, by name

The schema has 104 records for shape features. Most have been there since Edition 1. SolidCraft has several as own features:

| SolidCraft has it | Named only |
|---|---|
| hole, thread, chamfer, fillet, rib, boss, circular and rectangular pattern | pocket, slot, step, bead, joggle, knurl, marking, barring hole, taper, gear |

First only name them, with a count per kind. Reading a chamfer or a fillet as data has little use, because the face already shows it. Patterns are different: "4 of these" is worth keeping with the hole.

### Tasks and work orders

Edition 4 adds 28 records for tasks: `task_method`, `task_step`, `decision_point`, `looping_element`, `task_objective` and others. They describe work instructions, for example for maintenance. They are not machining steps and not toolpaths.

1. Name them: "1 work instruction with 6 steps".
2. Show the list later together with the process plan of the concept, with order, title and linked documents. Never as something SolidCraft can run.

### Acceptance tests

- [ ] A file with one `basic_round_hole` and one counterbore hole lists both, each with its face.
- [ ] A 4× pattern of holes gives one hole with count 4.
- [ ] A pocket and two slots are named with their counts.
- [ ] A task with a loop and a decision is named once. The loop doesn't stop the import.
- [ ] A plain process plan still counts as a process plan and not as a task.

**Small PRs:** all names belong to PR 1 of the concept and to #39233. Holes stay PR 2 and 3.

**Question for the maintainers:** should holes be written by default once a second program reads them? I recommend an option first, as in the concept.
