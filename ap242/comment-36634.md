**Formulas and tables in STEP: 175 more records that need one line in the message, not a reader**

The concept names four groups of records for sketches and steps. There is a fifth one next to them: expressions and mathematics, 154 records in Edition 1 and 175 since Edition 2. Examples are `plus_expression`, `comparison_less`, `maths_real_variable` and `explicit_table_function`. No issue mentions them.

**Where a user would meet them.** A formula is never alone in a file. It belongs to something else:

| Used by | Example | Issue |
|---|---|---|
| A parameter of a sketch or a step | width = 2 × height | this one |
| A condition for a variant | only if option A is chosen | #36635 |
| A table of values | stiffness over temperature | #36637 |

I found no public practice for them, and no program states publicly that it writes them from a model.

**Proposal**

1. Count a formula with the thing that uses it: "Not used: 3 parameters, 2 of them with a formula". Never as a group of its own.
2. When a parameter comes in later, show its formula as text next to the value. SolidCraft uses the value. The rule "no formulas or scripts from the file are run" from the concept stays.
3. Turning a simple formula (plus, minus, times, divided, other parameters) into a SolidCraft parameter would be a separate step after sketches come in.

**Acceptance tests**

- [ ] A parameter 40 mm with the formula 2 × 20 mm gives the value 40 mm and one line in the message.
- [ ] A value that doesn't fit its formula (41 instead of 40) keeps the value and says so.
- [ ] A formula that refers to itself doesn't stop the import.
- [ ] A formula without any user is counted under "other", with its record name.

**Small PR:** step 1 belongs to #39233 and needs no decision.

**Question:** is the value enough when a formula can't be used? I recommend yes. The body in the file is the reference in any case.
