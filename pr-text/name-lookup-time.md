# Commands: a very long edge name gets its answer in milliseconds, not in seconds

## Change

Commands and designs name an edge by its two faces, as in `F1:+z|F1:-y`. Looking up a long name could hold SolidCraft for seconds: a name with 1000 `|` in 2 KB took 0.7 s, and one with 3000 in 18 KB took 13 s. Such names come from two sides: a program that sends a wrong or hostile name, and a real design in which one face touches many fillets, as on an engraved plate. The name of such a face lists its neighbours, and each fillet among them has a `|` in its own name.

The time grew with the square of the name's length. A face name may hold a `|`, so the lookup split the edge name at every one of them, and each half of each split was read and compared with the faces of the body. The splits are made in `crates/doc/src/name_lookup.rs` at lines 1858, 1907, 2001, 2085 and 2222 of [`df6894798a`](https://github.com/tangency-labs/solidcraft/commit/df6894798a), and most of the time is spent in `history_names::matches`, which reads the half again for each face.

Now a name whose splits would hold more than 64 KB of text together (its length times the number of `|`) is split only between its two faces. That place is found by the brackets in the name. A shorter name is split as before. The longest name in the test files and sample designs of the repository needs 21 KB, a third of the limit.

What changes for a name past the limit: if it doesn't read as two faces, for example as the edges where three faces meet, it is no longer found by its name.

Changes a default: no

## Validation

Time of one `locate_edge` on a box with 6 named faces and 12 edges, optimised build on Linux, one run each. Before is `6603b15d9c`, which has the same lookup as `main`.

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

Two new tests in `crates/doc/src/name_lookup_parse_tests.rs`:

- `an_edge_name_finds_the_faces_it_found_split_at_every_bar` takes the edge names out of seven existing test files. Each is split exactly as before. It also checks the shorter way on them: no body made of the faces of the names around it has a face for each half of a split that is left out.
- `a_long_edge_name_is_compared_once_for_each_edge` counts comparisons, not time. An edge beside 3000 fillets costs as many as one beside 300, and is found. A name of 20,000 `|` that isn't two faces costs none.

The second check was also run once over every edge name in 374 test and design files of the repository: 4838 different names, 3864 of them two faces, 2249 splits left out, none with a face for both halves.

This commit on `df6894798a`, all tests of the `solidcraft-doc` crate: 3109 passed, 41 ignored, 1 failed. The one is `every_change_file_is_listed_in_name_order`. It reads a list that Cargo makes during the build, and this build had borrowed the list of another branch with one more file. On that branch, with its own list, it passes.

`cargo clippy -p solidcraft-doc --lib -- -D warnings`, `cargo fmt --all --check`, `cargo xtask lists` and `cargo xtask app-geometry`: pass.

## Integration status

One commit, three files in `crates/doc/src`: `name_lookup.rs`, `naming.rs` (one function is now visible in the crate) and `name_lookup_parse_tests.rs`. It applies to `df6894798a` without a conflict.
