STEP: keep the colour of one placed part, and export hidden bodies as hidden

### What are you trying to do

I colour one of twenty equal screws red, because it needs thread lock, and send the assembly. Or I hide the packaging in a design and export it. In both cases the other side should see what I see.

### What happens today

Read in the source at `47d91ba1d8`:

| Case | Import | Export |
|---|---|---|
| Colour and transparency of a body or a face | yes | yes |
| A second style that overrides the first on the same item | the one with the lower record number wins, which is mostly the overridden one | - |
| Colour of **one placed part** | dropped without a message | not possible, a look is saved per body, face and component |
| One placed part hidden | dropped without a message | not possible |
| Hidden body | comes in hidden | **goes out visible, without a message**, unless `visible_only` leaves it out |
| Body on two layers | the first layer becomes the folder | one layer |
| Colour of edges, line styles, point symbols | dropped without a message | not written |
| Pictures on a face, roughness, metal look | no | not written, no message |

I checked the import with small files written by hand:

| File | Expected | Result |
|---|---|---|
| Box in red, overridden by blue | blue | **red**, no message |
| Two equal plates in grey, the second one with its own red | grey and red | **both grey**, no message |

The free practice [Model Styling and Organization 1.10](https://www.mbx-if.org/home/wp-content/uploads/2026/08/rec_prac_styling_org_v1.10.pdf) describes all of this except pictures. Chapter 5 is about one placed part. The colour points to the placed part through the list of placements from the top of the assembly down to it. It works the same in all four editions, in AP214 and in the second edition of AP203.

### How you imagine it working

1. **Order of styles.** An overriding style replaces the one it names, whatever the order in the file. A face colour wins over a body colour, and a body colour over the colour of the part.
2. **Hidden bodies.** The export writes them with the `invisibility` record. Reading the file back gives the same hidden bodies. `visible_only` stays as it is. The reply has `hidden: n`, because someone may not want to send them at all.
3. **One placed part.** Import keeps the colour and the hidden state for this placement only. Export writes it back. Until the design can hold it, the import message names it: "1 placed part has its own colour, which is not used".
4. **The rest** is named: line styles, point symbols, a second layer, pictures. Export names a texture that was left out.

### Acceptance tests

- [ ] A body with a blue style and a red style that overrides it is red, whatever the record numbers are.
- [ ] A design with a visible and a hidden body goes out and comes back with one visible and one hidden body. The mass is the same.
- [ ] Two equal parts, one with its own red colour: only that one is red after import. Until this works, the message names one case.
- [ ] The same in a nested assembly that is used twice: only one of the four parts is red.
- [ ] A design without hidden bodies gives the same bytes as before.

### Small PRs, in this order

1. Order of overriding styles on import. A small fix that can start now.
2. `invisibility` on export and the count in the reply. It can start now.
3. Name the colour and hidden state of one placed part on import. A group for the message of #39233.
4. Save a look and a hidden state for one placement. This changes the design format and needs a design review first.
5. Read and write it.

**Questions for the maintainers**

1. **Should hidden bodies be written as hidden, or left out by default?** I recommend written as hidden. Leaving them out would lose data that people send today. The count in the reply makes it visible.
2. **Is a look for one placed part wanted in the design at all?** I recommend yes, but steps 1 to 3 don't depend on it.

### Related work

#13736 (index), #33468 (a material hides an imported colour), #36564 (colours in drawn annotations), #36565 (requirements on one placed part, which needs the same way to name a placement).
