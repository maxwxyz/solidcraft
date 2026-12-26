# Commands: a very long edge name gets its answer in milliseconds, not in seconds

## Change

Commands and designs name an edge by its two faces, as in `F1:+z|F1:-y`. Looking up a long name could hold SolidCraft for seconds: a name with 1000 `|` in 2 KB took 0.7 s, and one with 3000 in 18 KB took 13 s. Such names come from two sides: a program that sends a wrong or hostile name, and a real design in which one face touches many fillets, as on an engraved plate. The name of such a face lists its neighbours, and each fillet among them has a `|` in its own name.

The time grew with the square of the name's length. A face name may hold a `|`, so the lookup split the edge name at every one of them, and each half of each split was read and compared with the faces of the body. The splits are made in `crates/doc/src/name_lookup.rs` at lines 1858, 1907, 2001, 2085 and 2222 of [`df6894798a`](https://github.com/tangency-labs/solidcraft/commit/df6894798a), and most of the time is spent in `history_names::matches`, which reads the half again for each face.

Now a name whose splits would hold more than 64 KB of text together (its length times the number of `|`) is split only where both halves read as the name of a face. The parser for face names tells these places from a few readings of the name, so a curve with `:blend:` in its id and the older, numbered blends (`F3:blend:3`) are split where they were. A shorter name is split as before. The longest name in the test files and sample designs of the repository needs 21 KB, a third of the limit.

What changes for a name past the limit: if it doesn't read as two faces, for example as the edges where three faces meet, it is no longer found by its name.

Changes a default: no

## Validation

Time of one `locate_edge` on a box with 6 named faces and 12 edges, optimised build on Linux, one run each. Before is `6603b15d9c`, which has the same lookup as `main`. After is the first commit, `df498796d5`.

| Name | `\|` | Bytes | Before | After |
|---|---|---|---|---|
| `a\|a\|…` | 100 | 201 | 13.8 ms | 14.4 ms |
| | 300 | 601 | 83.8 ms | 0.03 ms |
| | 1000 | 2,001 | 729 ms | 0.04 ms |
| | 3000 | 6,001 | 5.6 s | 0.09 ms |
| `F1:+x\|F1:-y\|…` | 100 | 605 | 25.2 ms | 25.0 ms |
| | 300 | 1,805 | 171 ms | 0.02 ms |
| | 1000 | 6,005 | 1.6 s | 0.05 ms |
| | 3000 | 18,005 | 13.0 s | 0.12 ms |
| a valid name of one face with many fillets beside it, `F1:+z#[F5:blend(F2:side:l1\|F2:top),…]\|F1:-y` | 30 | 851 | 14.2 ms | 15.0 ms |
| | 100 | 2,881 | 143 ms | 4.7 ms |
| | 300 | 8,881 | 1.2 s | 14.3 ms |
| | 1000 | 29,881 | 13.3 s | 45.5 ms |

The first rows of each kind are under the limit and unchanged.

The second commit, `6190ea0e59`, finds the splits with the parser instead of by the brackets. That was measured in a debug build only, all three with the same program:

| Name | `\|` | Bytes | `main` | First commit | Second commit |
|---|---|---|---|---|---|
| `a\|a\|…` | 1000 | 2,001 | 2.8 s | 3.7 ms | 4.0 ms |
| `F1:+x\|F1:-y\|…` | 1000 | 6,005 | 10.2 s | 6.9 ms | 9.0 ms |
| one face with many fillets beside it | 300 | 8,881 | 5.6 s | 83.8 ms | 76.8 ms |
| | 10,000 | 308,881 | not run | 2.6 s | 2.7 s |
| the same face beside the curve `x:blend:y` | 300 | 8,893 | 5.7 s, found | 12.9 ms, not found | 76.6 ms, found |

The third commit, `f5607638b0`, reads each side by itself, so that it nests as deep as a name may. In a debug build that takes the face with 10,000 `|` from 2.9 s to 3.2 s. A made-up name can be read as an edge at up to 16 places, and each of them is compared with the body: 14 places in 28 KB take 4.8 s in that build. The time still grows with the length and not with its square.

The fourth commit, `f2e77c18c1`, takes names of up to 2 MiB, 1 MiB for each face, where the third found no place in a name over 1 MiB. Names up to 1 MiB take as long as before. Longer ones take time in step with their length, in a debug build 11 s for two faces with 17,000 fillets each (1.07 MB) and 22 s for two with 33,000 (2.09 MB).

Five new tests, the last one in `crates/doc/src/persistent_name/tests.rs` and the others in `crates/doc/src/name_lookup_parse_tests.rs`:

- `an_edge_name_finds_the_faces_it_found_split_at_every_bar` takes the edge names out of seven existing test files. Each is split exactly as before. It also checks the shorter way on them: it gives the same splits as reading both halves of each, and no body made of the faces of the names around it has a face for each half of a split that is left out.
- `a_long_edge_name_is_compared_once_for_each_edge` counts comparisons, not time. An edge beside 3000 fillets costs as many as one beside 300, and is found. A name of 20,000 `|` that isn't two faces costs none.
- `a_name_read_once_is_split_where_both_halves_read` compares the two ways over 30,000 texts put together at random, among them names that nest about as deep as they may, curves with `:blend:` in their id, numbered blends and nested blends in the older form.
- `a_long_edge_name_finds_its_edge_beside_any_face_that_reads` finds the edge between a face with 300 fillets around it and each of these forms, with either face first.
- `each_side_of_an_edge_nests_as_deep_as_a_name` puts a face with up to 32 nested `inner(...)` before and after a blend in the older form, and counts the readings of names made of many such blends: at most 64, however long the name is. It also puts two names together that are each as long as a name may be, and one byte longer.

At `f2e77c18c1`, in the `solidcraft-doc` crate: filter `name_lookup` 26 passed, 1 ignored; filter `persistent_name` 18 passed; filter `naming` 50 passed, 1 ignored. None failed.

All tests of the crate ran at the first commit only: 3109 passed, 41 ignored, 1 failed. The one is `every_change_file_is_listed_in_name_order`. It reads a list that Cargo makes during the build, and this build had borrowed the list of another branch with one more file. On that branch, with its own list, it passes.

Clippy with `-D warnings` on the library of `solidcraft-doc` at `f2e77c18c1`, `cargo fmt --all --check` at `6190ea0e59` and `rustfmt --check` on the files changed since: pass. `cargo xtask lists` and `cargo xtask app-geometry` at the first commit: pass.

## Integration status

Four commits, four files in `crates/doc/src`: `name_lookup.rs`, `persistent_name/parser.rs` and the tests in `name_lookup_parse_tests.rs` and `persistent_name/tests.rs`. They are on `df6894798a`.
