**Stated mass and inertia in a STEP file: there are records, but no public rule for them**

A catalogue part often comes as a hull without its inner parts. Then the supplier's mass is right and the mass from the volume is wrong. If the STEP file states the mass, SolidCraft should be able to offer it for the override in this issue.

| Value | Where in the file | Public practice |
|---|---|---|
| Volume, area, centre | check values of the shape | [Geometric Validation 4.6](https://www.mbx-if.org/home/wp-content/uploads/2024/05/rec_prac_gvp_v46.pdf). SolidCraft compares them |
| Density | property of the material | read today |
| **Mass** | a property with a mass measure | none for a stated mass. It usually comes as a [user attribute](https://www.mbx-if.org/home/cax/recpractices/) |
| **Moments of inertia** | `moments_of_inertia_representation`, one record type since Edition 1 | none |

**Proposal**

1. Keep a stated mass as an attribute of the part, with its unit and the name from the file (#36637).
2. If it differs from volume times density by more than 1 %, show both: "File: 2.40 kg. From the shape: 0.31 kg."
3. **The user decides.** A button takes the file's value into the override. It never happens by itself, because "mass" can mean the raw part, the painted part or an estimate.
4. Inertia needs a reference point, axes and a sign rule for the products. The record gives a matrix, and I found no public text that settles these. So show the numbers as written and don't offer them for the override yet.
5. On export, an overridden mass goes out as an attribute with the word "stated". The check values of the shape stay measured from the shape. A stated mass must not get into them.

**Acceptance tests**

- [ ] A cube of 10 mm in steel (7.85 g) with a stated mass of 20 g shows both values, and the design uses 7.85 g until the user takes the other.
- [ ] The same in pounds gives 20 g.
- [ ] After taking it, the parts list and the parent assembly use 20 g.
- [ ] A file with a moment of inertia gives one entry with the numbers as written, and no change to the part.

**Small PRs:** step 1 belongs to #36637, step 2 and 3 to this issue, after its override exists.

I know this issue only by its title. If its text already says how a value from a file is taken over, that comes first.
