STEP structure: a deeper usage record adds a part, and a usage with a quantity loses its assembly

Two assembly records give a wrong tree. Both have been in AP242 since Edition 1. SolidCraft's present reader has the same two faults, see {{new-step-usage-kinds}}.

## Seen in scx

Commit `3e3dc89396`, `scx_p21::product::read` and `instances()` on small files written by hand. An ordinary assembly with two placements is right.

| File | Expected | Result |
|---|---|---|
| Top > Sub > Plate, and a `SPECIFIED_HIGHER_USAGE_OCCURRENCE` that names this plate from the top | Top, Sub, 1 plate | Top, Sub, **2 plates**. The second is a child of Top with no name and no placement |
| An assembly with a screw, the usage written as one record of several types with `QUANTIFIED_ASSEMBLY_COMPONENT_USAGE` and count 4 | assembly with one screw, count 4 | the usage is refused (`BadParam`, index 3) and listed in `left_out`. The screw becomes a root of its own |
| A top part as `PRODUCT_DEFINITION_WITH_ASSOCIATED_DOCUMENTS` | assembly with 2 plates | right |

**Why.** `occurrence_kind` in `crates/scx-p21/src/product.rs:529` knows the kind `SpecifiedHigherUsage`, but nothing uses it afterwards. `instances()` at line 1353 adds a child for every occurrence. For the second case, the call at line 1259 takes the name of the record. A record of several types gives its first name, `ASSEMBLY_COMPONENT_USAGE`, and then the attributes are read from the wrong place.

## Proposed

1. `instances()` doesn't follow a `SpecifiedHigherUsage`. The occurrence keeps the two usages it refers to (`upper_usage`, `next_usage`), so a caller can find the placement it names. That is needed later for a colour or a tolerance on one placement.
2. For a record of several types, take the attributes from the part `PRODUCT_DEFINITION_RELATIONSHIP`, as the relations between representations already do.
3. An occurrence gets an optional quantity with its unit.
4. The other subtypes keep their kind and are listed if they aren't used: `PROMISSORY_USAGE_OCCURRENCE` is a placement that isn't final yet, `MAKE_FROM_USAGE_OPTION` isn't a placement at all.

## Checks

| Case | Expected |
|---|---|
| The first file | 3 nodes. The higher usage names the path Sub:1, Plate:1 |
| Two equal axles with two wheels each, all four wheels named from the top | 7 nodes: car, 2 axles, 4 wheels |
| The second file | 2 nodes, the screw below the assembly at x = 50 mm, quantity 4 |
| A quantity of 0.5 kg | the unit is kept |
| A higher usage whose parts don't fit together | listed in `left_out`, no node |
| The NIST files and SolidCraft's 47 regression files | the same trees as today |

## Pull request

One small pull request in `scx-p21`, plus the quantity in `Use` of `scx-step`. It touches the same file as [420](https://github.com/tangency-labs/scx/issues/420) and the second step of [427](https://github.com/tangency-labs/scx/issues/427), so agree on the order. The quantity and the kinds can be a second one.

## Sources

[PDM Schema practice 4.3](https://www.mbx-if.org/home/wp-content/uploads/2024/05/pdmug_release4_3.pdf), sections 4.1.2 and 4.2.1.1.

## Related

Tracker [436](https://github.com/tangency-labs/scx/issues/436).
