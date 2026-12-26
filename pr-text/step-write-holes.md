# STEP export: a design's holes can be written as holes, with diameter, depth and fit

## Change

A STEP file normally carries only the shape of a part. That a bore is an 8 mm H7 fit, or that two cylinders are one counterbored screw hole, is lost, and whoever quotes, inspects or machines the part has to work it out from the faces again. AP242, the current STEP standard, has records for exactly this.

With the new option `holes: true`, `file.export_step` writes the holes of the design's **Hole** features as such records beside the shape:

- **What:** simple holes, counterbores and countersinks, each with diameter, depth or through, bottom, recess, tolerance or fit, position, axis and its faces.
- **Source:** the Hole feature, never a guess from the shape. A round pocket made with a sketch and a cut is not written as a hole.
- **Tolerance:** that of a ⌀ dimension in the model annotations on the hole's wall, its counterbore or its countersink. With `pmi: true` the dimension on the face is written as well, as before.
- **Nothing is dropped silently:** the reply has `holes: {written, not_written}`. Tapped holes, unsupported kinds, holes and copies of holes that a later feature changed, closed or put material in, and what the chosen edition has no record for are named there with the reason.
- **Without the option nothing changes:** the file is the same as before, byte for byte.

#40815, on which this builds, reads these records, so an exported hole comes back with the same diameter, depth, fit and faces.

Part of #36642.

Changes a default: no

Test change: `schemas_and_the_key_check_agree` lists the new option `holes`; the kernel's sphere seam test passes the export function its new, empty list of holes. What both check is unchanged.

## Decisions

- **A pattern of four is four holes**, not one with a count. The standard's record holds the hole's place, and each hole keeps its own faces and may have its own tolerance: two equal holes with different tolerances stay different.
- **A part placed several times has its holes once**, on the part. As separate products or in one flat file each placed body has its own. Bodies chosen in a design with components keep their components (#31156), and two places that keep different bodies are two parts, each with its holes.
- **Edition 1, the default edition, has no holes.** It has `ROUND_HOLE`, but only as a machining feature of a process plan: the schema's rule `machining_feature_life_cycle` allows it only on a product definition at the stage `manufacturing planning`, and SolidCraft writes the designed part. Each hole is then named in `not_written`, with editions 3 and 4 as the way out. `ap242_edition` has no value for Edition 2, which has the counterbore and countersink records but no `BASIC_ROUND_HOLE`.
- **Two dimensions that disagree** on one diameter: the hole is written without a tolerance and named.
- **The export dialog is unchanged.** Its rows are written by hand, not made from the command's options, so the option is reachable by command, script and MCP. A row in the dialog can follow.

| `ap242_edition` | Holes | How a blind hole ends |
|---|---|---|
| 1 (default) | not written, each named | not written |
| 3 | written | not written, each named |
| 4 | written | written, flat or with the drill point's angle |

`docs/formats/step-holes.md` has the table of records and everything that is not written.

## Validation

At c342d36cc3, which has #40815 at a23a536bd5 and `main` at d5e61c2e0b:

- `solidcraft-engine --test integration`, filters `cmd::holes`, `cmd::file`, `step_merge`, `schema`, `hole_callout` and `export_step`: 1006 passed.
- `solidcraft-kernel-solidcore --lib`, filters `step_in` and `step_out`: 375 passed.
- `solidcraft-io --lib`, filters `step`, `pmi`, `hole` and `assembly`: 93 passed.
- `solidcraft-doc --lib`, filters `hole_callout`, `cost_tests`, `import` and `model_cache`: 444 passed.
- `solidcore-step --lib`: 487 passed; `solidcore-record --lib`: 101 passed.
- Clippy with `-D warnings`: clean for both of these, for `solidcraft-kernel-api`, `solidcraft-kernel-solidcore`, `solidcraft-kernel`, `solidcraft-doc` and `solidcraft-io` with all targets, and for `solidcraft-engine` with its library and its integration tests.
- The build with the stub kernel (`kernel-stub`) compiles for `solidcraft-kernel`, `solidcraft-doc`, `solidcraft-io` and `solidcraft-cli` with their tests, and for `solidcraft-engine` with its integration tests.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `skills`, `maths-copies`, `raw-files` and `licences --check`: passed.

The test build of `solidcraft-engine`'s own library needs more memory than the machine these ran on has, so CI covers it. Its `hostile_params_never_panic` tests last passed at ea983a4410 (5 passed).

**Checked against the published schemas.** The 17 files the tests write (at c2fddb2d2a) were checked record by record, simple records only: each is an entity of the AP242 schema with as many attributes as it has there, with none wrong. The files of Edition 3 were checked against that edition's schema, the others against Edition 4's. The rules (`WHERE`) of the schema were read, not run.

**Unchanged without the option.** Twelve files that existing tests export were written by the code before this change (#40815 at 2aada43163) and after it (c2fddb2d2a), both on the same `main`. Their data sections are identical; the header holds the time of the export.

Not run: the full suites, which CI covers, and a check of the files in another CAD program.

| Hole in the design | Read back from the file before | Read back with `holes: true`, Edition 4 |
|---|---|---|
| ⌀8 through, ⌀ dimension H7 | nothing stated | simple, 8 mm, `fit: H7`, through, its wall |
| ⌀6.6, 7 deep, 118° point; counterbore ⌀11 +0.2/0, 4 deep | nothing stated | counterbore, 6.6 mm, 7 mm deep, conical 118°; step 11 mm (0/+0.2), 4 mm deep; 4 faces |
| ⌀4 through, countersink ⌀8 at 90° | nothing stated | countersink, 4 mm, through; cone 8 mm at 90° |
| ⌀5, 6 deep, flat | nothing stated | simple, 5 mm, 6 mm deep, flat |
| Four holes of a pattern | nothing stated | four holes, each with its own faces |
| Part with one hole, placed twice | nothing stated | one hole on the part, listed at both places |

## Screenshots of the behavior (when observable)

A file's records and a command reply, no window. The records of the first hole above:

```
#713=LIMITS_AND_FITS('H','hole','7','');
#714=BASIC_ROUND_HOLE('Fit','',$,$,#712,#713,#711,.T.);
#715=BASIC_ROUND_HOLE_OCCURRENCE('Fit','',#17,.T.,#714);
#716=ITEM_IDENTIFIED_REPRESENTATION_USAGE('','',#715,#707,SET_REPRESENTATION_ITEM((#526)));
```

## Integration status

Built on #40815 and has it at a23a536bd5; that one lands first. `main` at d5e61c2e0b is merged in, without conflicts in that last step. Earlier merges met #31156 (chosen bodies keep their components): that export takes the holes as well now, with a test of its own.

- **#40761** (export with PMI) changes the same export functions. At 70bb6f8835 it conflicts in eight files: `crates/engine/src/cmd/file.rs`, `lib.rs` and `step_pmi.rs` of `crates/io`, the `lib.rs` of `crates/kernel` and of `crates/kernel-solidcore`, `step_out.rs`, `stub/export.rs` and the STEP writer's `product.rs`. Whichever lands second passes both the PMI and the holes on.
- **#40949** (checks every written record): if it lands first, `crates/engine/src/cmd/step_written_records.txt` needs these lines and its test a design with a counterbore, a countersink and a blind hole, exported with `holes: true` in Edition 4:

```
basic_round_hole 8 6
basic_round_hole_occurrence 5 0
counterbore_hole_definition 9 6
counterbore_hole_occurrence 5 0
countersink_hole_definition 12 9
countersink_hole_occurrence 5 0
explicit_round_hole 7 5
item_identified_representation_usage 5 5
positive_length_measure_with_unit 2 0
positive_plane_angle_measure_with_unit 2 0
round_hole_bottom_condition 7 7
```
