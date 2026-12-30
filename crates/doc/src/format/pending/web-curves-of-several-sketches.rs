//! A Web saves the curves it takes from sketches other than its own `sketch` in `other_sketches`,
//! `{"sketch": <sketch>, "curves": [<id>…], "number": <n>}` for each (#36495). The number is the one
//! the faces of those walls are named with. A Web that lost its first sketch in an edit lists all its
//! curves there and none in `curves`, and `last_sketch_number` is the highest number it has given
//! where the ones left don't show it. A Web of one sketch saves what it did before, and older
//! designs need no rewrite. The last release warns that the design is from a newer version, keeps the
//! field when it saves, and builds only the walls along the curves of the Web's own sketch.
