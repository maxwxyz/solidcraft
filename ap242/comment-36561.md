**Words of Edition 4, and one hint that is missing**

### What the new edition adds for a reader of tolerances

The attributes of the tolerance records didn't change in any edition. What grew is the list of words after the value:

| Edition | Words for tolerances | New |
|---|---|---|
| 1 | 15 | |
| 2 | 34 | 19, most of them for the reference feature: minimax, least squares, peak height, standard deviation, … |
| 3 | 34 | |
| 4 | 44 | `continuous_features`, `derived_feature`, `each_element`, `individually`, `offset_zone`, `separate_zones`, `stock`, `unspecified_angular_tolerance_zone_offset`, `unspecified_linear_tolerance_zone_offset`, `variable_angle` |

The 22 words for a datum reference are the same in all four.

A tolerance with a word that the reader doesn't know must not come in without it. "0.1, separate zones" and "0.1" are different requirements. #38945 lists such words by name. The coverage table in {{new-step-coverage-table}} would check the list against the schema, so a new edition can't add a word unnoticed.

Dimensions have no such list in the schema. Their words are plain text from tables 7 and 8 of the [PMI practice 4.1](https://www.mbx-if.org/home/wp-content/uploads/2024/06/rec_pracs_pmi_v41.pdf), for example `envelope requirement`. The practice is older than ISO 14405-1:2025. If that edition brought new words, STEP has no agreed text for them yet. I haven't read it. So an unknown text has to stay visible as written.

### The hint

`pmi` is off by default, and then the reply doesn't say that the file has tolerances. I think this is the most common way to lose them: the shape looks right and nobody knows about the option. One count is enough, and #39233 can carry it.

### Acceptance tests

- [ ] A flatness of 0.1 mm with `separate_zones` is listed as not read, with the word. It never comes in as a plain flatness.
- [ ] Each of the 44 words is either stored or named. The test takes the words from a list and not from the code.
- [ ] A dimension with an unknown text keeps the text in the list of what wasn't read.
- [ ] A file with 5 tolerances and `pmi` off: the reply gives the number 5.
