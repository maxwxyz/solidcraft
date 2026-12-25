**Words of Edition 4 that the open pull request doesn't have as types yet**

I compared the word lists of the four free schemas with the branch of #467. The list `geometric_tolerance_modifier` has 15 words in Edition 1, 34 in Editions 2 and 3, and 44 in Edition 4.

| Word | On the branch |
|---|---|
| `derived_feature`, `offset_zone`, `separate_zones`, `unspecified_linear_tolerance_zone_offset`, `unspecified_angular_tolerance_zone_offset`, `variable_angle` | kept as text, no type |
| zone form `symmetrical to` | kept as text, no type |
| filters (`GPS_FILTER`, `GPS_FILTRATION_SPECIFICATION`), since Edition 2 | not used |

Keeping them as text is right, because nothing gets lost. Two things are still worth adding:

1. **Reading:** a tolerance with a filter must say so. A value measured with another filter is another requirement. Named in the report is enough.
2. **Writing:** the words that are new in Edition 4 raise the edition of the file, or are left out with a warning when a lower one was named (decision 3). A test could go through all 44 words and check the first edition of each.

| Check | Expected |
|---|---|
| A flatness of 0.1 mm with each of the 44 words, one file each | the word comes back, typed or as text |
| The same, written without a named edition | Edition 1 for 15 words, 2 for 19, 4 for 10, if the rest of the file allows it |
| `separate_zones` with Edition 3 named | the tolerance is left out and listed, never written without the word |
| A flatness with a filter | read, with the filter named as not kept |

The names of the words and their first edition are in the coverage list that is proposed for SolidCraft ({{new-step-coverage-table}}). scx could use the same list.
