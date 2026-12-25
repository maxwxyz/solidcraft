**New since the concept: a published use case for materials, coatings and raw parts. Also missing: standard part classes**

### Materials

The concept says that no practice covers materials. There is now a use case of the PDM forum, still a draft: [Material and Properties 1.0](https://www.mbx-if.org/home/wp-content/uploads/2026/08/PDM-IF_UseCase_Material_and_Properties-V1.0.pdf) of August 2026. It is a description of needs for the XML form, no mapping yet. It still tells us which fields will come:

| Field | Example | SolidCraft today |
|---|---|---|
| Id, name, standard, owner, date | 1.4301, X5CrNi18-10, EN 10088 | name |
| Property with the conditions of its measurement | conductivity at 20 °C | density without conditions |
| Coating, one or several layers in order, with thickness | zinc 8 µm | none |
| Surface condition, one or several in order | shot peened | none |
| Raw part it is made from | cut from a bar | none |
| Alternative material | either of two alloys | none |

The use case gives a material to a part. A material for each body is not in it. SolidCraft has a material per body, so an export has to say when a part has bodies of different materials.

**What this changes in the plan.** Nothing in the first PRs. When typed attributes come (step 3 of the concept), id, standard and owner of a material should be three fields and not one text. Coating and surface condition are ordered lists. They can start as text attributes.

### Standard parts and classes

A screw from a catalogue often says what it is: class "hexagon head screw", standard ISO 4014, from a class library. The schema has 38 records for classes, collections and groups. No issue mentions them, and the import drops them without a message.

1. Keep class, class system and version as attributes of the part, for example `class: ISO 4014`.
2. Show them in the parts list as an optional column.
3. Never fetch a class library from the network because a file names it.
4. Groups of faces or bodies are named with a count. They are no components.

### Acceptance tests

- [ ] A screw with a class and a class system keeps both as attributes after insert, save and reopen.
- [ ] Two classes on one part are both kept.
- [ ] A class with a web address causes no network access.
- [ ] A part with two bodies of different materials: the export says that STEP gets the material per body and not one for the part, or names what is left out.

### Small PRs

1. Class and class system as text attributes, after PR 1 of the concept. 2. Column in the parts list. 3. Material id, standard and owner as own fields, with step 3 of the concept.

**Question for the maintainers:** should coating and surface condition get own fields later, or stay attributes? I recommend attributes until the use case has become a practice.
