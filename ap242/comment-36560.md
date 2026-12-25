**A small correction: STEP does have a place for surface texture as data, and it asks for almost the same fields as our record**

The proposal says that no agreed form as data was found. For the public practice that is right. [PMI 4.1](https://www.mbx-if.org/home/wp-content/uploads/2024/06/rec_pracs_pmi_v41.pdf) shows surface texture only as a drawing. The schemas have more.

**What the application model of Edition 4 describes** (free EXPRESS file, the part that says what the data means):

| Field | Values |
|---|---|
| Material removal | any process, required, not allowed |
| Lay, with an optional reference direction | |
| Manufacturing method, machining allowance | text, length |
| Parameter | about 65 names such as `ra`, `rz`, `rsm`, `wt`, `rk`, or one defined by the user |
| Limit | upper or lower, one-sided or two-sided |
| Sampling lengths, evaluation length, short and long wave filter | number, lengths |
| Hardness | value, method, optional depth and place |

**What stands in the file.** The records are `surface_texture_representation` and `hardness_representation`, both since Edition 1. They hold named values and a text for the measuring method, on a property named `surface_condition`. Which name stands for which field is written in the mapping tables of the standard. I haven't read those, and no public practice shows an example.

**What follows**

- **Read:** worth it. Show the record as "supplied by the file" with value, unit, method and face. It must not turn into a SolidCraft surface texture by itself, as long as the names aren't settled.
- **Write:** not yet. A file with guessed names would look right and be read by nobody. The drawing with its text stays the way to send it, as proposed.
- **Saved format:** nothing to change. Before the first design is saved with the record from `surface_texture.rs`, compare it once with the fields above. A field that is missing there couldn't be read later.
- The parameter names follow the older ISO 1302, which ISO 21920-1 replaced. Defaults can differ, so the edition of the standard has to stay with the value.

The forum has a member draft for surface texture as data. When it is public, writing should be looked at again.

**Acceptance tests**

- [ ] A file with one value of 0.8 µm and a measuring method on one face: one entry with value, unit, method and face.
- [ ] A range from 0.4 to 0.8 µm keeps both limits.
- [ ] A hardness with a depth keeps both values with their units.
- [ ] An export of a SolidCraft texture as data only still lists it as not written.

**Small PR:** name both in the message of #39233, then list them. No new saved data.

**Question for the maintainers:** none. The order of the proposal doesn't change.
