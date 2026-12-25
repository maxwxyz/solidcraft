The inch families are in Insert Part now. One thing still comes from the metric world: the **grade**.

For an inch bolt the window offers the metric list and starts with "8.8" ([`parts.rs:185`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/cmd/parts.rs#L185), [`dialogs_parts.rs:207`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/ui-egui/src/dialogs_parts.rs#L207)). That is an ISO 898-1 class. The separate `property_class` refuses inch parts for this reason and says "SAE and ASTM grades are not supported" ([`parts.rs:3001`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/engine/src/cmd/parts.rs#L3001)). So the same bolt can be saved as 8.8 through one field and is refused through the other. The grade ends up in the parts list, and someone orders by it.

**Suggestion**

1. First, small: inch bolts and nuts don't offer 8.8, 10.9 and 12.9. The list starts with "not stated". Bolts that are already saved keep their text.
2. Then the inch grades as names: SAE J429 grade 2, 5 and 8, ASTM A307 and A325 or F3125 for structural bolts, and the matching nut grades. Someone with the standards should confirm the list and which sizes each grade covers.
3. Strength values only from a checked source. The name alone already makes the parts list right.

Stainless classes for metric screws are #24215 and don't overlap with this.

Read in `main` at `47d91ba1d8`, not tried in the app.
