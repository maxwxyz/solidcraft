# Replies to the review notes on #40874

Head `f3c4de6e68ab829de6c935080688c73c7b933fd8`.

- 5058586882 and 5058586926 (centre depends on the order): Fixed in f3c4de6e68: with one factor for every direction, the box round bodies of parts placed apart is taken along the design's axes and its centre is then taken into the first body's part, so both orders give (4.793, 1.793, 0) in this example; a single body, bodies of one part and older readings are unchanged, and with a factor per axis the box stays along the first body's axes, because the factors are too.
- 5058586888 and 5058586930 (pasted without its bodies): Fixed in f3c4de6e68: the origin becomes the shifted point only when all the scaled bodies are copied along; a Scale pasted alone, or with only some of them, stays about the design's origin.
- 5058586933 (`timeline.edit`, other bodies): Fixed in f3c4de6e68: a Scale that names no point and is given other bodies is about the origin a new one would be about, the design's for bodies of several parts; numbers given in the edit count, and with the same bodies the saved reading stays.
- 5058586936 (redefine, other bodies): Fixed in f3c4de6e68: the saved origin is carried over only when the redefinition keeps the bodies.
- 5058586928 (format notes): Fixed in f3c4de6e68: both notes now say that an edit keeps the older reading when it keeps the point and the bodies.
- 5058586940 (schema of a reference): Fixed in f3c4de6e68: the schema refuses an edge with another snap than the middle whatever else is given, as the reader does, and `references_match_the_reference_reader` covers it with every other form.

Head `17cd7756144f92b8d35411d0e52cdb52210b02af` on `claude/stoic-wright-urfip9`, one commit after `f3c4de6e68`; not on the branch of the pull request yet.

- 5059155079 (nearest corner searched in `crates/doc`): Fixed in 17cd775614: the vertex reference and the body it is on now share one helper that asks solidcore's existing `cad_geom::vec_geom::nearest_point` with the body as the key, so no distance is measured in `crates/doc` for this and the results are unchanged.
