**More things an export loses, for the list in this issue**

The issue names joints, cables, sketches, holes and views. I went through what a design can hold and what the STEP writer has records for, at [`47d91ba1d8`](https://github.com/tangency-labs/solidcraft/commit/47d91ba1d84e0b78e2f288ce1e6621805e85f92a). These should be in the list too:

| In the design | In the file | Said today |
|---|---|---|
| Tolerances, datums, dimensions, notes when `pmi` isn't set | no | nothing. The option isn't in the help text of `file.export_step` either |
| Description and other fields of a part | number, revision and name only | nothing |
| Material values other than density | no | nothing |
| Texture, roughness, metal look | only colour and opacity | nothing |
| **Hidden bodies** | yes, and **visible** | nothing, unless `visible_only` leaves them out |
| Construction planes, axes and points | no | nothing |
| Exploded views, motion studies | no | nothing |
| Point clouds | no | nothing |
| Weld data (the beads go out as bodies) | no | nothing |
| Requirements and other data that came from an imported STEP file | no | nothing, see #39239 |
| Mesh bodies | no | a warning, good |

**Two lines need care**

1. **Hidden bodies are the opposite of a loss.** The other side sees something the sender had hidden, maybe on purpose. The line should say "2 hidden bodies are in the file and will be visible". {{new-step-appearance}} proposes to write them as hidden.
2. **PMI without the option** is the most common case. "12 annotations are not in the file, because `pmi` is off" is enough. Without this line the sender thinks that the tolerances went along.

**Two kinds of lines.** Something can be left out because STEP or SolidCraft can't write it, or because the user chose so. A script should be able to tell them apart, for example with `reason: "not_supported"` and `reason: "option_off"`. Then a later version that can write joints only changes the reason.

**Acceptance tests to add**

- [ ] A part with 3 tolerances and `pmi` off: the reply lists 3 with the reason that the option is off.
- [ ] A design with one visible and one hidden body: the reply names one hidden body in the file.
- [ ] A part with a description: the reply names it, until it is written.
- [ ] `visible_only` leaves out one body: the reply names it with the reason that the option is on.
- [ ] A design with nothing of this kind gives no line apart from the one on features.

#39896 (joints and cables) can stay as it is. The rows above can follow one by one with the same form.
