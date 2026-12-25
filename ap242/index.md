# STEP AP242: what the standard holds and what our issues cover

Checked on 2026-12-25. Working paper for a coverage study, not an issue text. One row per area of the schema, then the order of work, how the texts in this folder are meant to be used, and the sources.

**In one paragraph.** The four editions share one schema that grows from 1726 to 2407 record types. An existing issue covers 23 of 59 areas fully and 28 in part. 8 areas have none. What is missing is mostly not another PMI issue. It is the shapes that are not plain solids, a second state of a part (flat and bent), quality reports on the shape, notices about export control and signatures, and one test that keeps this table true.

## Basis

| What | State |
|---|---|
| SolidCraft | `main` at [`47d91ba1d8`](https://github.com/tangency-labs/solidcraft/commit/47d91ba1d84e0b78e2f288ce1e6621805e85f92a) (2026-12-25), read in the source. 18 small STEP files of our own were read with a build of this commit (results below) |
| scx | clone of the fork at `3e3dc89396`, plus the branches of the open and landed pull requests. Read in the source. Only the structure reader `scx-p21` was built and run with some of the same files |
| Issues | the copies on the branch `claude/brief-issues`, with all comments, of 2026-12-25 |
| Schema | the free long form EXPRESS files of Editions 1 to 4, counted by script |
| Practices | every public PDF of the forums was opened. No paid standard was read |

Issue numbers without a name in front are in `tangency-labs/solidcraft`. "scx 427" is an issue in `tangency-labs/scx`.

## The editions in numbers

| | Edition 1 | Edition 2 | Edition 3 | Edition 4 |
|---|---|---|---|---|
| Published | 2014-12 | 2020-04 | 2022-12 | 2025-08 |
| Identifier in the file | `442 1 1 4` | `442 3 1 4` | `442 4 1 4` | `442 7 1 4`, also `442 5 1 4` |
| Record types (entities) | 1726 | 2122 | 2140 | 2407 |
| New / removed | | 396 / 0 | 21 / 3 | 274 / 7 |
| Named types / enumerations | 370 / 46 | 450 / 64 | 464 / 66 | 528 / 76 |
| Record types in areas an issue covers fully | 500 (29.0 %) | 565 (26.6 %) | 571 (26.7 %) | 586 (24.3 %) |
| … in part | 936 (54.2 %) | 1203 (56.7 %) | 1215 (56.8 %) | 1399 (58.1 %) |
| … not at all | 290 (16.8 %) | 354 (16.7 %) | 354 (16.5 %) | 422 (17.5 %) |
| Record types named in the code: SolidCraft reads | 180 (10.4 %) | 182 (8.6 %) | 182 (8.5 %) | 181 (7.5 %) |
| SolidCraft writes | 168 (9.7 %) | 169 (8.0 %) | 169 (7.9 %) | 168 (7.0 %) |
| scx reads, with what has landed | 234 (13.6 %) | 242 (11.4 %) | 244 (11.4 %) | 251 (10.4 %) |
| scx reads, with open PRs | 401 (23.2 %) | 453 (21.3 %) | 461 (21.5 %) | 475 (19.7 %) |
| scx writes, with what has landed | 162 (9.4 %) | 162 (7.6 %) | 162 (7.6 %) | 165 (6.9 %) |
| scx writes, with open PRs | 230 (13.3 %) | 242 (11.4 %) | 248 (11.6 %) | 251 (10.4 %) |

How to read the lower half: "record types named in the code" counts schema names that the reader or writer mentions. It says how much of the vocabulary is known, not how well it works.

**What changed for a reader**

- No edition changes the order or number of the attributes of an existing record. I compared all of them by script. One reader fits all four editions.
- Edition 2 loosens some types. A `styled_item` may have no style, a tolerance per unit length may use an angle, and the attributes of a `point_style` are optional.
- Edition 2 adds breakdowns, interfaces, scan data, curved triangles, hole features, harness, additive setup, requirements, UUID groundwork and data equivalence.
- Edition 3 is small: named curve paths, basic round holes, placeholders with leader lines.
- Edition 4 adds shape quality (85 records), risk and person types (74), limits for composite plies (39), tasks and work orders (28), tessellated and hybrid B-rep (14), UUIDs (8) and new words for tolerances.
- [Edition 5](https://www.iso.org/standard/93277.html) is a committee draft. Slides of the forum name fasteners, materials and coatings, export control, screw threads and structured notes for it, and 2027 as the year. These are plans.

## Table 1: state per area

Entities are counted per edition. "Reads", "writes" and "round trip" are SolidCraft without scx. A round trip means read, write and read again. scx is given as main, then what the open pull requests add.

### A. Geometry

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| A01 | Exact and faceted solids | 29 / 29 / 33 / 34 | GVP 4.6 for checks | yes | yes | yes | read, write | + balls and rings (#497, #538) |
| A02 | Surface models and shells | 10 / 11 / 11 / 10 | none of its own | part: shells yes; face based models and trimmed surfaces in a `geometric_set` no | part: shells | yes for shells | shells | + face based models (#527) |
| A03 | Wireframe, paths and 2D shape | 23 / 27 / 28 / 28 | Supplemental Geometry 1.3 for single curves | no: free curves are counted in a message | no | no | named | + read curve sets, wireframes, plane drawings (#527) |
| A04 | CSG, primitives, swept solids, volumes | 42 / 66 / 66 / 61 | none | no, silent beside a solid | no | no | named as "constructed solids" | no change |
| A05 | Curve and surface kinds | 85 / 103 / 105 / 110 | none of its own | part: all common kinds; locally refined splines and curve bounded surfaces refused by name | part: common kinds | yes for common kinds | common kinds | + composite curves (#527) |
| A06 | Tessellated geometry (triangles) | 20 / 21 / 21 / 21 | Tessellated 3D Geometry 1.1 | yes: solids, shells, faces, surface sets | no | no | read; write landed | read, write |
| A07 | Curved triangles and Edition 4 mesh topology | 0 / 3 / 3 / 17 | none | no: named as unsupported | no | no | refused by name | no change |
| A08 | Point clouds and scans | 0 / 11 / 11 / 11 | none | no, silent | no | no | not named | no change |
| A09 | Construction geometry | 2 / 2 / 2 / 2 | Supplemental Geometry 1.3 | no: comes in as bodies or not at all | part: only an axis for a dimension | no | comes in as bodies | + own list per part, read (#494) |
| A10 | Alternative and representative shapes | 5 / 5 / 5 / 5 | Alternative Shapes 1.0 | no: every shape becomes a body, or a part of its own (measured below) | no | no | read; names landed | no change |
| A11 | Units, measures, contexts, text, Part 21 sections | 115 / 118 / 118 / 118 | General Testing Instructions 2.1 | yes; anchor, reference and signature sections skipped | yes, always mm | yes | yes | + short parameters, inch as a simple unit (#537) |
| A12 | Shape quality and equivalence results | 180 / 271 / 273 / 358 | none | no, silent | no | no | no | no |

### B. Product and assembly

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| B01 | Products, versions, names, descriptions | 32 / 38 / 38 / 41 | PDM Schema 4.3, Assembly Structure 4.0 | part: number, revision and description only with `split_to_files` | part: number, revision, name | name yes, rest no | part | + descriptions (#460, #469) |
| B02 | Assembly structure and usage | 38 / 45 / 45 / 45 | Assembly Structure 4.0 | part: tree and placements; quantity, designator, substitutes no | part: tree and placements | yes for the tree | tree, designator read | + designator written (#469) |
| B03 | Configurations, options, effectivity | 37 / 53 / 53 / 54 | Configuration Management 1.3 (XML) | no, silent | no | no | named | no change |
| B04 | Documents and external references | 30 / 35 / 35 / 35 | External References 3.1, Assembly Structure 4.0 | no: parts in other files are missing | no | no | part | read, write landed (#450, #464) |
| B05 | People, approvals, contracts, changes, projects | 107 / 125 / 125 / 130 | PDM Schema 4.3, Change Management 0.6 (XML, draft) | no, silent | no; author and organisation in the header | no | named | no change |
| B06 | Packages and AP242 XML | uses general records | File Compression 1.3, Assembly Structure 4.0 | no: refused; #39704 and #39705 are open | no | no | by decision not in scx | by decision not in scx |
| B07 | Persistent identifiers | 1 / 2 / 2 / 10 | Persistent IDs 1.8 | no | no; face names as an option | no | no | read, write landed (#461, #465) |
| B08 | Breakdowns and interfaces | 10 / 38 / 38 / 39 | Assembly Structure 4.0 for breakdowns (XML) | no, silent | no | no | no | no change |
| B09 | Classification, collections and groups | 26 / 38 / 38 / 38 | PDM Schema 4.3, use case Fasteners 1.1 | no, silent | no | no | no | part of attributes (#460) |

### C. PMI, views and drawings

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| C00 | Shape aspects (what PMI and properties point to) | 17 / 18 / 18 / 18 | PMI 4.1 | part | part | part | part | + (#467, #470) |
| C01 | Dimensions and limits | 22 / 22 / 22 / 24 | PMI 4.1 | part, only with `pmi: true`, then not kept | part, only with `pmi: true` | no | part | + modifiers, formats, limits (#470) |
| C02 | Geometric tolerances and zones | 37 / 41 / 41 / 43 | PMI 4.1 | part, only with `pmi: true` | part, only with `pmi: true` | part | part | + 34 of 44 modifiers, zones (#467) |
| C03 | Datums and datum systems | 15 / 15 / 15 / 16 | PMI 4.1 | part, only with `pmi: true` | part, only with `pmi: true` | part | part | + all modifiers (#467) |
| C04 | Surface texture, hardness, filters | 2 / 4 / 4 / 4 | PMI 4.1 as a drawing only | no, silent | no | no | no | as text of a note (#455) |
| C05 | Joining, bonds and welds | 4 / 4 / 4 / 4 | Unicode Strings 1.0 for symbols; Harness for bonds | no, silent | no | no | no | as text of a note (#455) |
| C06 | Notes, tables, default tolerances | 9 / 11 / 11 / 11 | PMI 4.1 | no, silent | no | no | no | read, write (#454, #456) |
| C07 | Drawn PMI: annotations, text, leaders | 80 / 84 / 89 / 91 | PMI 4.1, PMI Polyline 2.3, Tessellated 1.1 | no, silent | no | no | no | read, write (#468, #478) |
| C08 | Saved views, cameras, sections | 28 / 30 / 30 / 30 | PMI 4.1, Alternative Shapes 1.0 for exploded views | no, silent | no | no | no | read, write (#477, #478) |
| C09 | 2D drawings and draughting symbols | 35 / 35 / 35 / 35 | none current | no, silent | no | no | named | plane curves (#527) |
| C10 | Words of new ISO and ASME editions | uses general records | PMI 4.1 | no | no | no | no | part |

### D. Appearance

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| D01 | Colours, styles, rendering, textures | 61 / 65 / 65 / 65 | Styling and Organization 1.10 | part: body and face colour; an overriding style is ignored | part: body and face colour, opacity | yes for bodies and faces | part | + mesh and drawing colours |
| D02 | Layers and visibility | 4 / 4 / 4 / 4 | Styling and Organization 1.10 | yes: first layer as folder, hidden bodies hidden | part: folder as layer; hidden bodies go out visible | part | part | no change |

### E. Check values

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| E01 | Check values for geometry | uses general records | GVP 4.6 | part: volume, area, centre | no | no | read, write | + faces, edges, box, meshes (#488, #492) |
| E02 | Check values for assemblies | uses general records | GVP 4.6, Assembly Structure 4.0 | no | no | no | read landed (#482) | write (#539) |
| E03 | Check values for PMI | uses general records | PMI 4.1 | no | no | no | read, write | + drawn PMI (#468, #477) |
| E04 | Check values for attributes, composites, mechanisms | uses general records | Attributes 1.8, Composite Validation 1.0, Kinematics 1.3 | no | no | no | no | attributes, composites (#519, #463) |
| E05 | Mass, moments of inertia | 1 / 1 / 1 / 1 | GVP 4.6 does not cover inertia | no, silent | no | no | no | no |

### F. Properties

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| F01 | Properties and user attributes | 36 / 42 / 42 / 42 | User Defined Attributes 1.8 | part: text on parts, only with `split_to_files` | no | no | no | read, write (#460, #469) |
| F02 | Material designation and properties | 7 / 7 / 7 / 7 | use case Material and Properties 1.0 (XML, draft) | part: name and density | part: name and density | yes for both | name, density | + material as product (#474) |
| F03 | Expressions and mathematics | 154 / 175 / 175 / 175 | none | no, silent | no | no | no | no |

### G. Design intent

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| G01 | Sketches, parameters and constraints | 61 / 61 / 62 / 62 | none | no, silent | no, silent | no | no | no |
| G02 | Construction history and solid features | 59 / 60 / 60 / 60 | none | no, silent | no, silent | no | no | no |
| G03 | Holes and form features | 76 / 100 / 103 / 104 | none public; test rounds 54 to 57 had hole cases | no, silent | no, silent | no | named | carriers of attributes only (#460) |

### H. Mechanisms

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| H01 | Mechanisms, links and pairs | 66 / 66 / 66 / 66 | Kinematics 1.3 (XML) | no, silent | no; #39896 will say so | no | named | by decision not in scx |
| H02 | Motion paths, results, states | 47 / 47 / 47 / 47 | Kinematics 1.3 (XML) | no, silent | no, silent | no | named | by decision not in scx |
| H03 | Assembly constraints (mates) | 13 / 19 / 19 / 19 | none | no, silent | no, silent | no | no | no |

### I. Composites

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| I01 | Composite plies, laminates, materials | 18 / 24 / 24 / 24 | Composite Materials 4.4, Composite Validation 1.0 | no, silent | no | no | plies come in as parts | read, write (#457, #463) |
| I02 | Composite length and area indicators, layup allowances | 0 / 0 / 0 / 39 | Composite Materials 4.4, chapter 4 | no, silent | no | no | no | no |

### J. Harness

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| J01 | Wiring harness and cable cross-sections | 11 / 30 / 30 / 30 | EWIS tutorial 3.0 and test suites (XML) | no, silent | no; #39896 will say so | no | no | carriers of attributes only (#460) |

### K. Additive manufacturing

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| K01 | Additive manufacturing setup | 0 / 5 / 5 / 5 | none | no, silent | no | no | no | no |

### L. Machining and planning

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| L02 | Machining, process planning and tasks | 22 / 25 / 25 / 53 | use case Work Order 1.0 (XML) | no, silent | no | no | no | no |

### M. Requirements and evidence

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| M01 | Requirements, verification, analysis | 11 / 21 / 21 / 21 | Cross-Domain Exchange 1.0 for the QIF side | no, silent | no | no | no | no |
| M02 | As-built items, observations, states | 6 / 26 / 26 / 28 | use case As-Designed and As-Planned 1.0 (XML) | no, silent | no | no | no | results through QIF (#472) |
| M03 | Risk, experience, person types, positions | 0 / 0 / 0 / 74 | none | no, silent | no | no | no | no |
| M04 | Rules, messages, information rights, retention | 32 / 39 / 39 / 38 | use case Export Control 1.1 (XML) | no, silent | no | no | no | no |

### N. Archive and protection

| ID | Area | Records in Ed. 1 / 2 / 3 / 4 | Public practice | SolidCraft reads | SolidCraft writes | Round trip | scx main | scx open PRs |
|---|---|---|---|---|---|---|---|---|
| N01 | Long-term archive | uses general records | LOTAR (EN/NAS 9300 series), GVP 4.6 | no | no | no | part | part |
| N02 | Signatures and protection | uses general records | none; Part 21 has a signature section | no, skipped | no; own signed designs exist | no | kept as text | no change |

## Table 2: issues, gaps and next steps

Covered: **full** means that a concept handles reading, writing and what is reported as lost. **Part** means that something in the area has no text yet. Size: S up to about 300 changed lines, M up to about 1000, L more, XL a series.

### A. Geometry

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| A01 | #13799, scx 417, 418 | part | compound shapes (`compound_shape_representation`) and the named shape elements of Edition 3 | no | name compound shapes in the import list | S | [comment-39233](comment-39233.md), [new-step-constructed-solids](new-step-constructed-solids.md) |
| A02 | #36644, scx 427 | part | trimmed surfaces in a geometric set, non-manifold surface models | no | read `face_based_surface_model` as a surface body | S | [comment-36644](comment-36644.md) |
| A03 | #35301, #14122, #36644, scx 427 | part | writing curves and points; loops and wireframe models beside a solid | no, 3D sketches exist | bring free curves in as a 3D sketch | M | [comment-36644](comment-36644.md) |
| A04 | none | none | everything: reading block, cylinder, sphere, Boolean trees, extruded, revolved and swept disk solids; naming volumes | no, the operations exist | name them, then build the simple ones | M | [new-step-constructed-solids](new-step-constructed-solids.md), [scx-new-constructed-solids](scx-new-constructed-solids.md) |
| A05 | #13799, scx 418, 427 | part | locally refined splines, curve bounded and rectangular composite surfaces, spline volumes | no | name each refused kind once with a count | S | [new-step-constructed-solids](new-step-constructed-solids.md), [scx-new-constructed-solids](scx-new-constructed-solids.md) |
| A06 | #36644, #35861, #3925, scx 419 | full | nothing without a text | no, mesh bodies exist | export `as_is` from the concept on #36644 | M | - |
| A07 | #36644 (named only) | part | reading any of the 17 kinds | no: they can be split into flat triangles | read as a flat mesh with a stated error | M | [comment-36644](comment-36644.md), [scx-comment-419](scx-comment-419.md) |
| A08 | #36644 (named only) | part | reading and writing | no, point clouds exist | read `point_cloud_dataset` into a point cloud | S | [comment-36644](comment-36644.md), [scx-comment-427](scx-comment-427.md) |
| A09 | #37224, scx 427 | part | writing axes, planes, points and curves of a design | no, the feature exists | write planes, axes and points | M | [comment-36644](comment-36644.md), [scx-comment-427](scx-comment-427.md) |
| A10 | #36644 | part | other states of a part (folded and flat, raw and machined, exploded, deformed) | no, the flat pattern exists | bring in the main shape only and list the others | M | [new-step-part-states](new-step-part-states.md) |
| A11 | #36579, #34015, #33773, scx 292 | part | a word when sections are skipped, temperature and time units in properties | no | name skipped sections | S | [new-step-handling-notices](new-step-handling-notices.md) |
| A12 | #36633, postponed there | part | everything: 358 records, 15 % of Edition 4 | no for reading, own checks in #39289 for writing | name the report and its verdict | M | [comment-36633](comment-36633.md) |

### B. Product and assembly

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| B01 | #36637, scx 420 | part | names in several languages, second part numbers, categories | no | fill number and revision on a normal insert (planned in #36637) | S | [comment-36635](comment-36635.md) |
| B02 | #36635, #31156, #36565, scx 420 | part | quantity, alternates, substitutes, made-from; three usage kinds read wrongly (measured below) | no | read the usage kinds correctly | S | [new-step-usage-kinds](new-step-usage-kinds.md), [scx-new-usage-kinds](scx-new-usage-kinds.md), [comment-36635](comment-36635.md) |
| B03 | #36635 (postponed), #24799 | part | a mapping at all; the practice was missed so far | no, configurations exist | name the configuration a file was filtered for | M | [comment-36635](comment-36635.md), [comment-24799](comment-24799.md) |
| B04 | #36635, #39272, scx 430 | full | nothing without a text | no, linked parts exist | first PR of #36635 | S | - |
| B05 | #24799 (requirements), #36635 (named) | part | what STEP can hold and what a CAD program should show | yes, data management | name approvals and changes; feed RFC 0022 | S | [comment-24799](comment-24799.md), [comment-39233](comment-39233.md) |
| B06 | #36646, #37706, #36635 | full | nothing without a text | no | #39704 | M | - |
| B07 | #36632, #25618, scx 429 | full | nothing without a text | no | concept on #36632 | M | - |
| B08 | #36635 (one line) | part | breakdown trees, interface connectors, attachment slots | yes, for more than a list | name them | S | [comment-36635](comment-36635.md), [comment-39233](comment-39233.md) |
| B09 | none | none | class of a part (standard parts), groups of items | no, properties are enough | keep class and standard as properties | S | [comment-36637](comment-36637.md) |

### C. PMI, views and drawings

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| C00 | #36549, #36561, scx 423 | full | nothing without a text | no | #39743 | M | - |
| C01 | #36561, #36562, #36550, scx 424 | full | without `pmi` nobody is told; ISO 14405 words of Edition 4 | no, being built | #39072 | M | [comment-36561](comment-36561.md) |
| C02 | #36561, #36562, #36552, scx 423 | full | six modifiers and one zone word untyped in scx; filters | no, being built | #39072, #38945 | M | [comment-36561](comment-36561.md), [scx-comment-423](scx-comment-423.md) |
| C03 | #36551, #36561, scx 423 | full | nothing without a text | targets: yes, #36551 | #36551 | M | - |
| C04 | #36560, scx 425 | part | texture and hardness as data: the schema has records | yes, #40681 | write the texture as text and drawing first | M | [comment-36560](comment-36560.md) |
| C05 | #23752, #36636, scx 425 | part | the four joint records; welds exist only in the XML model | no, welds exist | name joints and give a weld its text | M | [comment-23752](comment-23752.md) |
| C06 | #36553, #36559, scx 425 | full | title block data | no, being built | #39549 | M | - |
| C07 | #36564, #36627, scx 426 | full | pictures and symbols inside a callout | read-only view item | concept on #36564, claimed | L | [comment-36564](comment-36564.md) |
| C08 | #36554, #36564, scx 426 | part | exploded views | no, views exist | write named views with a camera | M | [new-step-part-states](new-step-part-states.md), [comment-36564](comment-36564.md) |
| C09 | none (#29554 asks for other formats) | none | a decision: name drawing sheets, do not read them | no | name them | S | [comment-39233](comment-39233.md), [comment-13736](comment-13736.md) |
| C10 | #36548, #36550 | part | a check of our word lists against each schema edition | no | test in the coverage table | S | [new-step-coverage-table](new-step-coverage-table.md), [scx-comment-423](scx-comment-423.md) |

### D. Appearance

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| D01 | #33468, #36564 (drawing colours) | part | colour of one placed part, overriding styles, line styles, textures | no | colour of one occurrence | M | [new-step-appearance](new-step-appearance.md) |
| D02 | none open | part | hidden state on export, second layer, groups | no | write `invisibility` | S | [new-step-appearance](new-step-appearance.md) |

### E. Check values

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| E01 | #36633, scx 428 | full | nothing without a text | no | concept on #36633, claimed | M | - |
| E02 | #36633, scx 428 | full | nothing without a text | no | concept on #36633 | M | - |
| E03 | #36562, scx 426, 428 | full | nothing without a text | no | after #36562 | M | - |
| E04 | #36637, #36640, #36636, scx 428 | full | nothing without a text | no | counts of attributes | S | - |
| E05 | #24248 (does not name STEP) | none | reading a stated mass or inertia, writing it | no, overrides are in work | keep a stated mass as an attribute | S | [comment-24248](comment-24248.md) |

### F. Properties

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| F01 | #36637, #23211, scx 420 | full | nothing without a text | typed metadata, #25201 | PR 1 of #36637 | M | - |
| F02 | #36637, scx 420 | full | the draft use case was not known yet | no, material cards exist | PR 1 of #36637 | M | [comment-36637](comment-36637.md) |
| F03 | none | none | 175 records that belong to other areas: formulas, tables, spaces | no | count them with the record that uses them | S | [comment-36634](comment-36634.md) |

### G. Design intent

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| G01 | #36634 | full | nothing without a text | no, sketches exist | step 2 of the concept on #36634 | L | - |
| G02 | #36634 | full | nothing without a text | no, the timeline exists | name them | XL | - |
| G03 | #36642 | part | what is tested today; patterns, ribs, knurls and other kinds by name | no, holes exist | write holes as an option | L | [comment-36642](comment-36642.md) |

### H. Mechanisms

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| H01 | #36636 | full | nothing without a text | no, joints exist | after the XML reader | L | - |
| H02 | #36636 (later) | part | named positions and motion studies as states | no, motion studies exist | one position per saved state | M | [comment-36636](comment-36636.md) |
| H03 | #36636 (title only) | part | the 19 records of the schema | no, joints exist | name them, list the parts they join | S | [comment-36636](comment-36636.md) |

### I. Composites

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| I01 | #36640, scx 435 | full | nothing without a text | yes, a layup object | concept on #36640 | L | - |
| I02 | #36640 (splices only), #13736 slice 9 | part | the other 20 kinds of indicator; scx has none of them | yes, a layup object | list them with the ply table | M | [comment-36640](comment-36640.md) |

### J. Harness

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| J01 | #36639 | full | nothing without a text | yes, connectors and wires | after the XML reader | XL | - |

### K. Additive manufacturing

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| K01 | #36641 | full | nothing without a text | yes, a build setup | name it | M | - |

### L. Machining and planning

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| L02 | #36642 | part | 28 task and work order records of Edition 4 | yes | name them | S | [comment-36642](comment-36642.md) |

### M. Requirements and evidence

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| M01 | #36643 | full | nothing without a text | yes | name them | L | - |
| M02 | #36643 | part | observations, tests and states; the use case was not known yet | yes | name serial numbers and lots | M | [comment-36643](comment-36643.md) |
| M03 | none | none | 74 records of Edition 4 | yes, not a CAD job | name them in one line | S | [comment-36643](comment-36643.md), [comment-39233](comment-39233.md) |
| M04 | none | none | usage rights and security class must be visible to the user | no, a notice is enough | show them on import | S | [new-step-handling-notices](new-step-handling-notices.md) |

### N. Archive and protection

| ID | Issues and PRs | Covered | Missing in the issues | Needs a new feature first | Next small step | Size | Text here |
|---|---|---|---|---|---|---|---|
| N01 | #36562, #36633 (parts of it) | part | one check that tells whether a file is fit for an archive | no | a check report on an exported file | M | [new-step-archive-check](new-step-archive-check.md) |
| N02 | #39239 (never carried along) | none | a word that the file was signed | no | name the signature on import | S | [new-step-handling-notices](new-step-handling-notices.md) |

## What "100 %" should mean

No program reads the whole schema, and the free sources name no conformance classes for AP242. So "conforms to AP242" can't be checked by anybody outside. The forums measure **capability by edition and file kind** instead. I suggest four promises that a test can check:

| Promise | Means | Test |
|---|---|---|
| 1. Nothing disappears silently | Every record that carries meaning is used, kept, or named with a count | The table in `new-step-coverage-table.md`: each of the 2407 names has a state |
| 2. What both sides know comes across | For each capability with a public practice: read, show, write, read again | One small own file per capability and edition, compared after a round trip |
| 3. What SolidCraft can't use goes back out unchanged | Kept records are written again while the part is unchanged (#39239) | Import, export, compare the records |
| 4. The files we write are valid | No unknown name, no wrong attribute, no record of a newer edition | A schema check of our own output for each edition |

**Completeness on paper only** would be: a reader for each of the 2407 names, a claim of a conformance class nobody can look up, or export of sketches and risk records that no other program is known to read.

The state "named" is good enough for areas without a public practice and without a SolidCraft feature. It is honest and small. It isn't good enough for shape, PMI, structure and colours.

```mermaid
flowchart LR
  A["2407 record types"] --> B{"Used by SolidCraft?"}
  B -- yes --> C["read, shown, written"]
  B -- no --> D{"Carries meaning?"}
  D -- no --> E["helper record, listed as such"]
  D -- yes --> F["named with a count (#39233)"]
  F --> G["kept with the part (#39239)"]
  G --> H["written back while the part is unchanged"]
```

## Order of work

| Step | What | Issues and texts | Why here |
|---|---|---|---|
| 1 | Say what was not used and not written | #39233, #39234, `comment-39233.md`, `comment-39234.md`, `scx-comment-427.md` | ends silent loss for all 59 areas at once |
| 2 | Coverage table and test | `new-step-coverage-table.md` | keeps step 1 true for every later change |
| 3 | Wrong results first | `new-step-usage-kinds.md`, `scx-new-usage-kinds.md`, first steps of `new-step-appearance.md` and `new-step-part-states.md` | these change mass, count or position without a message |
| 4 | Part number, revision, attributes on a normal insert | #36637, `comment-36635.md` | small, and most files have them |
| 5 | PMI and views, IDs, check values | #36561, #36562, #36564, #36632, #36633 | under way |
| 6 | Notices on export control, usage rights, signatures | `new-step-handling-notices.md` | small, no new feature needed |
| 7 | Shapes that are not plain solids | #36644, `comment-36644.md`, `new-step-constructed-solids.md` | features exist already |
| 8 | Keep unused records and write them back | #39239, `comment-39239.md`, `scx-new-unused-records.md` | needs step 1 and stable faces |
| 9 | XML: structure, then configurations, joints, harness | #36646, #36635, #36636, #36639 | all four use one reader |
| 10 | Archive check | `new-step-archive-check.md` | builds on 2 and 5 |
| 11 | Areas that need a feature first | #36640, #36641, #36642, #36643 | named and kept until then |

**Dependencies that matter:** 8 needs 1. 10 needs check values (#36633) and the schema check from 2. Joints and harness need the XML reader. Everything else can start alone.

**Move to scx.** scx is ahead of SolidCraft's present kernel in PMI, triangle shapes, IDs and external files. About 160 record types are named by both readers, about 90 more only by scx including what has landed. A few things are the other way round. scx writes swept surfaces as splines and leaves out curves in the parameter space, SolidCraft writes both today. The coverage table needs a column for each kernel, so that the difference is visible before the move.

## Where it stands in the code

SolidCraft at `47d91ba1d8`:

| Finding | Place |
|---|---|
| Records of an unknown kind are skipped without a word | [`step_in/mod.rs:688`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/kernel-solidcore/src/step_in/mod.rs#L688) |
| Unknown shape items are skipped without a word | [`step_in/mod.rs:1290`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/kernel-solidcore/src/step_in/mod.rs#L1290) |
| Only `PRODUCT_DEFINITION` counts as the root of an assembly | [`step_in/mod.rs:2660`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/kernel-solidcore/src/step_in/mod.rs#L2660) |
| `SPECIFIED_HIGHER_USAGE_OCCURRENCE` is read like a normal placement | [`step_in/mod.rs:640`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/kernel-solidcore/src/step_in/mod.rs#L640) |
| The style with the lower record number wins, also over an overriding one | [`step_in/mod.rs:652`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/kernel-solidcore/src/step_in/mod.rs#L652) |
| Anchor, reference and signature sections are skipped | [`p21.rs:1370`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/solidcore/crates/solidcore-record/src/step/p21.rs#L1370) |
| Dimensions are read and then not kept | [`annotation_import.rs:75`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/cmd/annotation_import.rs#L75) |

scx at `3e3dc89396`: the reader is in `crates/scx-p21/src/product.rs` and `crates/scx-step/src/`, the report of unused records in `crates/scx-step/src/unused.rs` on the landed branches.

### Measured with own files

The files are in `testfiles/`. I wrote them by hand from the schema, and they were not checked with a schema checker. SolidCraft was the function `step_import` of the default reader at `47d91ba1d8`, on Linux. That is the reader behind `file.insert_step`. The app itself was not started, so a message that the app adds later would not show here.

| File | Content | Result in SolidCraft |
|---|---|---|
| `00_control_assembly` | two placed plates | right |
| `01_root_with_documents` | the same, top part with a document | **1 plate at the origin**, assembly lost, message about an unreachable part |
| `02_specified_higher_usage` | one plate in a subassembly, named once more from the top | **2 plates**, no message |
| `03_quantified_usage` | 4 screws as a quantity, at x = 50 mm | **1 screw at the origin**, no assembly, no message |
| `06_csg_only`, `08_swept_disk_only`, `12_face_based_surface` | one shape of a kind that isn't read | refused: "the file has no solids" |
| `07_csg_beside_brep` | a box, and a Boolean tree beside it | the box, no message |
| `09_point_cloud_beside_brep` | a box and a point cloud | the box, no message |
| `10_construction_plane` | a box and a reference plane | the box, no message |
| `11_anchor_signature` | a plate, with a signature section | the plate, no message |
| `13_overriding_colour` | red, overridden by blue | **red**, no message |
| `14_rights_beside_brep` | a plate with a security class and a usage right | the plate, no message |
| `15_tessellated_solid` | a tetrahedron as triangles | right, one closed mesh body |
| `16_curved_triangles` | the same as curved triangles | refused, the message names the record |
| `17_states_by_practice` | folded and flat shape of one part | **2 parts**, no message |
| `19_quality_report` | a box with a failed quality result | the box, no message |
| `20_colour_of_one_placement` | two grey plates, one with its own red | **both grey**, no message |

The structure reader of scx at `3e3dc89396` (`scx-p21`) with the same files: 01 is right. 02 has the extra plate. 03 loses the usage and lists it as refused. 17 gives two parts.

## Files in this folder

Placeholders in double braces, for example `{{new-step-part-states}}`, stand for the number of a new issue. Publish the new issues first, then fill in the numbers in all files.

**New issues in `tangency-labs/solidcraft`**

| File | Subject |
|---|---|
| `new-step-usage-kinds.md` | **bug**: an extra part, a lost assembly, a lost position |
| `new-step-coverage-table.md` | list of all records with a state, checked by a test |
| `new-step-handling-notices.md` | show export control, usage rights and signatures from a file |
| `new-step-appearance.md` | colour of one placed part, order of styles, hidden bodies on export |
| `new-step-part-states.md` | folded and flat, cast and machined, exploded |
| `new-step-constructed-solids.md` | primitives, swept solids, Boolean trees |
| `new-step-archive-check.md` | one report that says whether a file can be checked again later |

**Comments in `tangency-labs/solidcraft`**

| File | Target | Subject |
|---|---|---|
| `comment-13736.md` | #13736, instead of a new main issue | the whole picture, numbers, order |
| `comment-39233.md` | #39233, claimed (#40678) | a plain word for every area |
| `comment-39234.md` | #39234, claimed by another contributor | more losses on export |
| `comment-39239.md` | #39239 | how to find what belongs to a kept record |
| `comment-36635.md` | #36635 | configurations, spare parts, quantities, several numbers |
| `comment-36633.md` | #36633, claimed | quality and comparison reports |
| `comment-36644.md` | #36644, claimed | curves, scans, curved triangles, reference geometry |
| `comment-36637.md` | #36637 | use case for materials, classes of standard parts |
| `comment-36636.md` | #36636 | assembly constraints, saved positions |
| `comment-36642.md` | #36642 | holes in test rounds, other features, tasks |
| `comment-36643.md` | #36643 | designed and planned structure, observations, risks |
| `comment-36640.md` | #36640 | areas and points with special rules |
| `comment-36634.md` | #36634 | formulas |
| `comment-36561.md` | #36561, claimed (#39072) | words of Edition 4, hint when PMI is off |
| `comment-36560.md` | #36560 | surface texture and hardness as data |
| `comment-36564.md` | #36564, claimed | exploded views, symbols and pictures |
| `comment-23752.md` | #23752 | welds: what STEP can hold |
| `comment-24248.md` | #24248 | stated mass and inertia |
| `comment-24799.md` | #24799 | input for RFC 0022 |

**Edits of own texts**

| File | Target |
|---|---|
| `edit-13736.md` | two comments on #13736: table rows, one table with product names |
| `edit-36633.md` | the concept on #36633, one sentence |
| `scx-edits.md` | scx 420, 423, 424, 425, 435, 436 |

**For `tangency-labs/scx`**

| File | Target | Subject |
|---|---|---|
| `scx-new-usage-kinds.md` | new issue | **bug**: an extra part, a refused usage |
| `scx-new-unused-records.md` | new issue | hand over unused records and take them back |
| `scx-new-constructed-solids.md` | new issue | primitives, swept solids, Boolean trees |
| `scx-comment-436.md` | scx 436 | where the remaining areas belong |
| `scx-comment-427.md` | scx 427 | kinds without a group in the report |
| `scx-comment-423.md` | scx 423 | words of Edition 4 |
| `scx-comment-419.md` | scx 419, closed | curved triangles. Optional |

The texts of #23752, #24248 and #24799 were not among the copied issues. I know only their titles. Read the issue before posting there.

`entities.tsv` has one line for each record type: first and last edition, area, and which reader and writer names it.

`testfiles/` has the STEP files of the table above. They are written by hand for this check and can be used as a start for regression tests.

## Search for duplicates before proposing a new issue

Searched in the list of all open titles (`issues/open-titles.tsv`) and in the copied issue texts.

| New text | Searched for | Closest hits, and why they don't fit |
|---|---|---|
| `new-step-part-states.md` | flat pattern, unfold, folded, exploded, flexible, machined, casting | #26406 lets a plugin write a flat pattern as its own file. #36644 is about two forms of the **same** shape and says that folded and flat "need their own proposal" |
| `new-step-constructed-solids.md` | CSG, primitive, swept, half space, Boolean tree | #669 is a question about another source format. #35301 and #14122 are about curves |
| `new-step-appearance.md` | occurrence colour, instance colour, hidden, invisibility, texture, line style | #33468 is about a material hiding a colour. Hidden bodies on import are done. Nothing on export or on one placed part |
| `new-step-handling-notices.md` | signature, signed, classification, export control, confidential, usage right | none about STEP. #39239 only says that signatures are never carried along |
| `new-step-archive-check.md` | archive, LOTAR, long term | none. #36562 has a loss report, #36633 has check values. Neither gives one verdict for a file |
| `new-step-usage-kinds.md` | duplicate, twice, quantity, usage, occurrence, position, placement, the three record names | none in the titles or the copied texts. #36635 is about linked files, #36565 about PMI on placements |
| `new-step-coverage-table.md` | coverage, schema check, conformance, express | #2664 is about mutation testing of STEP code. #13736 has a table by hand, without a test |
| `scx-new-usage-kinds.md` | usage, occurrence, quantified, higher usage | no copied scx issue names these records. None of the 114 branches of the scx fork changes this code |
| `scx-new-unused-records.md` | unused, unread, records, extra data | scx 427 names unused records and doesn't hand them over. The general way to carry extra data from decision 6 in scx 436 has no issue in our copies |
| `scx-new-constructed-solids.md` | CSG, primitive, swept | scx 427 names them as "constructed solids" and stops there |

## Assumptions and what is uncertain

- The classification of 2407 records into areas is mine. It is in `entities.tsv`, so it can be corrected line by line. Many records serve several areas. Each is listed once, under the area it was made for.
- "Named in the code" was counted by script from string literals outside tests. The counts for open scx pull requests are upper bounds.
- SolidCraft and scx move quickly. Four of the issues were claimed on the day of this check (#36564, #36633, #36644, #39233). Texts for them are written as additions for work in progress.
- ISO texts are paid and were not read. Statements about meaning come from the free schema, the free practices and the ISO catalogue.
- What Editions 3 and 4 added is taken from comparing the schemas. The public ISO scope is the same for Editions 2, 3 and 4.
- Practices that only members can read exist for surface texture, holes, threads, materials and structured notes. Their content is unknown to me.
- Part 4443, which looks like a web interface for AP242, belongs to another protocol. I found no published AP242 schema for JSON.

## Sources

All opened on 2026-12-25.

| What | Address |
|---|---|
| Editions 1 to 5 in the ISO catalogue | [1](https://www.iso.org/standard/57620.html), [2](https://www.iso.org/standard/66654.html), [3](https://www.iso.org/standard/84667.html), [4](https://www.iso.org/standard/84300.html), [5, draft](https://www.iso.org/standard/93277.html) |
| Schema of Edition 4 | [EXPRESS long form](https://standards.iso.org/iso/ts/10303/-442/ed-7/tech/express/mim_lf.exp), [XML domain model](https://standards.iso.org/iso/ts/10303/-4442/ed-5/tech/xml-schema/domain_model/DomainModel.xsd) |
| Schemas of Editions 1 to 3 | [EXPRESS schemas](https://www.mbx-if.org/home/mbx/resources/express-schemas/), [XML schemas](https://www.mbx-if.org/home/mbx/resources/xsd-schemas/) |
| Practices | [CAx](https://www.mbx-if.org/home/cax/recpractices/), [PDM](https://www.mbx-if.org/home/pdm/recpractices/), [harness](https://www.mbx-if.org/home/ewis/recpractices/) |
| Use cases of the PDM group | [overview](https://www.mbx-if.org/home/pdm/usecases/) |
| Test rounds 1 to 59 | [CAx test rounds](https://www.mbx-if.org/home/cax/testrounds/) |
| What programs declare, by edition | [implementation coverage](https://www.mbx-if.org/home/cax/implementation-coverage/) |
| Edition 4 notes | [new and changed records](https://www.steptools.com/docs/stp_aim/notes_ap242e4.html) |
| Archive standard | [LOTAR parts and status](https://lotar-international.org/lotar-standard/) |
| Public test models | [NIST](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0) |
