**Configurations, spare parts and quantities: a practice exists for the XML form, and three usage kinds need care in STEP files**

### 1. There is a practice for variants

The concept leaves variants and effectivity to a later RFC and names no public rule for them. The PDM forum has one, for the XML form of AP242: [Configuration Management 1.3](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_ap242xml_config_mgmt_v1.3.pdf) of October 2025. It covers a product with its options, which part belongs to which option, and validity by date, lot, serial number or version.

What a CAD user needs from it first:

| In the file | What SolidCraft should do |
|---|---|
| The structure of **one** built configuration | open it as today, and show the name of the configuration |
| All variants at once, with rules | say it. "This file holds 3 configurations. All parts of all of them were read." Without this message, two engines sit in the same place |
| Validity by date or serial number | show it as text on the part. No filter yet |

A full product with rules belongs to a data management system. SolidCraft has its own configurations (`config.table`). Filling these from a file would be a later proposal.

### 2. Usage kinds that a normal reader gets wrong

These are in STEP files since Edition 1. The [PDM Schema practice 4.3](https://www.mbx-if.org/home/wp-content/uploads/2024/05/pdmug_release4_3.pdf) explains them.

| Record | Meaning | Risk |
|---|---|---|
| `specified_higher_usage_occurrence` | names one deep placement, for example the left wheel of the second car | it isn't a new part. Counted as one, a part appears twice |
| `quantified_assembly_component_usage` | 12 screws, or 0.5 kg of glue, often without a position | the count gets lost, or the part sits at the origin |
| `promissory_usage_occurrence` | this part will be in there somewhere, details follow | it looks like a normal placement |
| `alternate_product_relationship` | part B may replace part A anywhere | lost |
| `assembly_component_usage_substitute` | part B may replace A in this place | lost, or both parts come in |
| `make_from_usage_option` | the part is made from that raw part | the raw part looks like a child |

The first two already give a wrong model today: one plate too many, or a screw at the origin without its assembly and count. That is a bug with its own issue, {{new-step-usage-kinds}}. The last three are dropped without a message (read in the source, not run).

**Proposed behaviour**

- A placement comes only from a real usage with a position. The other records never create a body.
- A quantity without a position gives one body and a count in the parts list. The unit is kept, so 0.5 kg doesn't turn into one piece.
- Spare parts and substitutes are listed as text on the part. The use case [Alternate and Substitute Parts 1.0](https://www.mbx-if.org/home/wp-content/uploads/2025/02/PDM-IF_Use_case_Alternate_and_Substitute_Parts_v1.0.pdf) says that this doesn't work both ways: B for A doesn't mean A for B.
- A raw part is named as "made from". It isn't a child.

### 3. Several numbers and languages for one part

A part can have a number from the customer and one from the supplier, and names in several languages ([Multi-Identifiers 1.0](https://www.mbx-if.org/home/wp-content/uploads/2025/02/PDM-IF_Use_case_Multi-Identifiers_v1.0.pdf)). SolidCraft has one number and one name.

1. Take the number of the organisation that sent the file, or the first one if that isn't clear.
2. Keep the others as properties with their owner, for example "Number (supplier)".
3. Take the name in the language of the app if there is one, otherwise the first.

### 4. Breakdowns and interfaces

The schema has trees that aren't assemblies, such as "all hydraulic parts" or "front section", and interface points between parts. These are 39 records, most of them since Edition 2. The import should name them. It must not build a second assembly from them.

### Acceptance tests

- [ ] A car with two equal axles of two wheels each, where one wheel is also named by `specified_higher_usage_occurrence`, has four wheels.
- [ ] 12 screws given as a quantity, without a position, give one row with count 12.
- [ ] The same with 0.5 kg gives 0.5 kg.
- [ ] A substitute doesn't add a body, and the part says which part may replace it.
- [ ] A raw part is not in the mass of the assembly.
- [ ] A file with two configurations gives a message with both names.
- [ ] A part with names in German and English keeps both.

### Small PRs, in this order

1. Usage kinds: read them correctly ({{new-step-usage-kinds}}), name the rest. It can start now, without the XML work.
2. Quantity in the parts list.
3. Alternates, substitutes, "made from", further numbers and names as properties. They need the properties of #36637.
4. Configuration name and validity from the XML form, after #39705.

**Question for the maintainers**

When a file holds several configurations, should SolidCraft ask which one to open? I recommend a message first and a choice later. The rules can be long, and a wrong filter is worse than all parts.
