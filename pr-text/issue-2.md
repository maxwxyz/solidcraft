Title: Deleting a placement hands its contacts, named selections and hidden state to another placement

### What happened

A placed body is known by a name such as `Block (Part:3)`, and the first placement's body has the plain name `Block`. When a placement is deleted, its name becomes free and another placement can get it. Three things saved under the old name then silently apply to the other placement:

- an intended contact (`assembly.intended_contact.add`),
- a named selection,
- the hidden state of a body.

The intended contact matters most: interference detection then reports a real clash between two parts as "intended", because somebody once declared that for a part that no longer exists.

There are two ways to get there.

### Steps to reproduce: a new copy takes the name

1. Make a component `Part` with one block and place it three times.
2. Declare the contact between `Block (Part:3)` and `Block (Part:2)` as intended, and save `Block (Part:3)` as the named selection "Third".
3. Delete `Part:3`. The named selection now correctly selects nothing (`"selected": 0, "skipped": 1`).
4. Place the component again, so that the new block overlaps the second one by 5 mm. The new placement is called `Part:3`.

Seen: "Third" selects the new block (`"selected": 1`), and `inspect.interference` reports the 500 mm³ clash with `"intent": "intended: declared (glued)"`.

Expected: the new placement has nothing to do with the deleted one. "Third" still selects nothing and the clash is an ordinary clash.

```json
[
 {"command":"component.create","params":{"name":"Part"}},
 {"command":"solid.box","params":{"length":10,"width":10,"height":10,"body_name":"Block"}},
 {"command":"component.activate","params":{"component":0}},
 {"command":"occurrence.copy","params":{"component":"Part","translate":[30,0,0]}},
 {"command":"occurrence.copy","params":{"component":"Part","translate":[60,0,0]}},
 {"command":"assembly.intended_contact.add","params":{"a":"Block (Part:3)","b":"Block (Part:2)","reason":"glued"}},
 {"command":"named_selection.save","params":{"name":"Third","items":[{"type":"body","name":"Block (Part:3)"}]}},
 {"command":"selection.delete","params":{"occurrences":["Part:3"]}},
 {"command":"named_selection.apply","params":{"selection":"Third"}},
 {"command":"occurrence.copy","params":{"component":"Part","translate":[35,0,0]}},
 {"command":"named_selection.apply","params":{"selection":"Third"}},
 {"command":"inspect.interference","params":{}}
]
```

### Steps to reproduce: the first placement is deleted

1. Place the component three times as before.
2. Save the first placement's body `Block` as the named selection "First" and hide it.
3. Delete `Part:1`. The second placement's body is now called `Block`.

Seen: "First" selects the second placement's block, and that block is hidden although nobody hid it.

Expected: "First" selects nothing, and the second block stays visible.

```json
[
 {"command":"component.create","params":{"name":"Part"}},
 {"command":"solid.box","params":{"length":10,"width":10,"height":10,"body_name":"Block"}},
 {"command":"component.activate","params":{"component":0}},
 {"command":"occurrence.copy","params":{"component":"Part","translate":[30,0,0]}},
 {"command":"occurrence.copy","params":{"component":"Part","translate":[60,0,0]}},
 {"command":"named_selection.save","params":{"name":"First","items":[{"type":"body","name":"Block"}]}},
 {"command":"browser.visibility","params":{"items":["Block"],"visible":false}},
 {"command":"selection.delete","params":{"occurrences":["Part:1"]}},
 {"command":"named_selection.apply","params":{"selection":"First"}},
 {"command":"selection.get","params":{}}
]
```

Run both with `solidcraft-cli run file.json --results`.

### SolidCraft version and OS

0.73.0 (release build, `7d8c105d`), Linux x86_64.

### Screenshots

`bilder/2-named-selection-before-1280x720.png` (the second block is selected by "First"), `bilder/2-hidden-before-1280x720.png` (the second block has disappeared)
