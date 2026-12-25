**Areas and points with a special rule: 20 kinds, not only splices**

The concept takes "splice areas" from chapter 4 of [Composite Materials 4.4](https://www.mbx-if.org/home/wp-content/uploads/2026/01/Rec_Pracs_Composites_V4.4.pdf). That chapter covers more. Edition 4 has 39 records for it, named *limited length or area indicators*. Each says: at this point, along this line or in this area, something special is allowed, forbidden or needed.

| For the shop floor | Records |
|---|---|
| Don't do this here | no splice, no ply drop-off |
| Do this here | stitching, darting, potting, surface preparation, edge sealing |
| This is still allowed here | wrinkles, porosity, a larger deviation of the fibre angle |
| Take a sample here, start here | core sample, strategy point, guide curve |
| Edges | manufacturing edge of the part and of a ply |
| Joints of plies | butt splice, overlap splice |
| Anything else | user defined |

A missed "no splice" area can scrap a part. So these belong to the first readable list and not to a late step.

**Proposal**

1. Name them in the first message: "1 layup with 24 plies, 3 areas with special rules".
2. List them with the ply table: kind, the table or ply it belongs to, place, the document it refers to.
3. Select one to see the point, line or area on the part.
4. Write back together with the ply table, under the same condition as in the concept.

A kind that SolidCraft doesn't know is listed as "user defined" only if the file says so. Otherwise it is shown with its record name.

**Acceptance tests**

- [ ] A laminate with a no-splice area and a strategy point lists two entries with the right kind.
- [ ] An entry without a place is listed and says "no place given". The place is optional in the schema.
- [ ] A reference to a document shows its number and doesn't open anything.
- [ ] The count in the message is the same as the number of rows.

**Small PRs:** step 1 with #39233, step 2 as part of PR 2 of the concept.

The kernel scx needs the same. Its open work on plies (scx 435) doesn't have these records yet.

**Question for the maintainers:** none beyond those in the concept.
