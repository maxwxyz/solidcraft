Replace a surface, sketch or face that later steps use, and see first which steps can follow

### What are you trying to do

I shape a housing with a parting surface. Trim, Split Body and Thicken use it. Later I draw a better surface and want the later steps to use the new one. Today I open every step and pick again. In a long design it is easy to miss one.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`timeline.redefine`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/edit.rs#L233) changes one feature at a time.
- [`sketch.replace`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_clipboard.rs#L56) puts the content of another sketch into a sketch, and the features stay on it. It is the right idea, but only for sketches.
- [`sketch.repair_link`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_links.rs#L72) gives one linked curve a new source.
- [`timeline.dependents`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/edit.rs#L238) already lists what depends on a feature.
- No command was found that gives all later steps a new input at once.

### How you imagine it working

A command **Replace Input**, from the right-click menu of a body, sketch or construction plane:

1. Pick the new object.
2. A list shows every step that uses the old one: which pick, and what it becomes. Three states: **follows**, **needs a pick**, **not possible** with the reason.
3. A click on a row shows the old and the new pick in the view. A missing pick can be made right there.
4. Rows can be switched off, so a step keeps the old object.
5. OK changes everything in one undo step. Cancel changes nothing.

What may be used to find the new edge or face:

- a body as a whole always follows
- an edge or face follows if the new object has exactly one with the same name or the same place in the list of picks
- if two fit, the tool asks. It never guesses.

```json
{"command": "timeline.replace_input", "params": {
  "from": {"body": "Parting"}, "to": {"body": "Parting 2"}, "preview": true}}
```

With `preview` it only returns the list.

### How to check

A block of 40 × 30 × 20 mm. A flat sheet over the whole block at z = 10 mm. Split Body cuts the block with the sheet, Thicken makes a second body of 1 mm from the same sheet. Then a second sheet: tilted, from z = 8 mm at x = 0 to z = 16 mm at x = 40.

| | First sheet | After the replacement |
|---|---:|---:|
| lower part of the block | 12,000 mm³ | 14,400 mm³ |
| thickened sheet | 1,200 mm³ | 1,223.765 mm³ |

The second value of the last row is 40 · 30 · √1.04 · 1.

- [ ] Both steps follow in one operation, with the volumes above.
- [ ] One undo brings back 12,000 and 1,200 mm³.
- [ ] A step that uses an edge that the new sheet doesn't have is listed as **needs a pick**. OK stays possible, and the step keeps the old object.
- [ ] A new object that comes later in the timeline than a step is refused for that step, and the message names both.
- [ ] A replacement that would make an object depend on itself is refused.
- [ ] The preview alone changes nothing: same file content before and after.
- [ ] Save, reopen, rebuild: same volumes.

### Where the work goes

All in the app: the list of references, the matching by name, the window and the command. The kernel is not involved.

### Related

NEW-08 gives edges and faces a name that features can use. With it, a list of edges can be replaced by changing the name's content. Both work without each other. #27442 is about curves that stay stale after a change.
