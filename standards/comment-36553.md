The text here leaves open to which dimensions ISO 2768:2026 and ISO 22081:2021 apply. Their published scopes answer a part of it:

| Edition | Linear and angular sizes | Distances |
|---|---|---|
| [ISO 2768:2026](https://www.iso.org/standard/85741.html) | yes, linear sizes from 0.5 to 4000 mm | **excluded** |
| [ISO 22081:2021](https://www.iso.org/standard/72514.html) | yes | **excluded**, it covers only integral features and sizes |
| ISO 2768-1:1989 (withdrawn) | yes | it speaks of linear and angular dimensions in general |

Source: the scopes in [ISO open data](https://www.iso.org/open-data.html), read on 25 December 2026. I haven't read the standards themselves.

**What this means for the window**

- With ISO 2768:2026 chosen, "Applies to" can't tick **distances**. The example with all three ticked fits the 1989 edition or a company table.
- Distances then need a rule of their own, or `annotation.check` lists them as "no general tolerance".
- Moving a design from the 1989 edition to 2026 takes the tolerance away from its distances. The preview has to name them. It isn't an update of the same table.

This also matters for the check in the list above where a width and a centre distance have the same number: with the 2026 edition only the width gets a limit, which is what the check already expects.
