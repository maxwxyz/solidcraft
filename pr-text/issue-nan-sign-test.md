<!-- Title: Test sparse_reduce_matches_dense_bit_for_bit fails in a build without optimisation: it compares the sign of NaN -->

`linalg::tests::sparse_reduce_matches_dense_bit_for_bit` in `solidcraft-sketch` fails every time when the crate is built with `opt-level = 0`.

The test runs the sparse and the dense reduction on matrices that hold NaN and infinities and compares the results bit for bit. In the case `20x130, tol 0.000000001, budget inf, strongest false`, three of the 2600 entries differ. All three are NaN on both sides and differ only in the sign bit: `0x7ff8000000000000` against `0xfff8000000000000`. The sign of a NaN that arithmetic produces is not specified in Rust and can change with the optimisation level, so the reductions agree and the test asks for too much.

**Expected:** the test treats two NaN entries as equal and compares all others to the bit.

**Where:** `assert_reduces_as_dense` in `crates/sketch/src/linalg.rs`, on commit `efee8d53f94ab303afb30535c75b65e00b218633`; the file is the same on `602567986293d3b5f76ffe8e7a5a579dd4458e71`. Linux x86-64.

**Not checked:** the project's own dev profile, which builds with `opt-level = 1`. Users are not affected.
