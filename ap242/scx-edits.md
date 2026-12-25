# Edits to scx issues by maxwxyz

Small corrections of the issue texts. Each has the old and the new wording. The closed issues 429 and others are left alone.

## 420, "Seen in scx"

**Old**

> The product's and the formation's own descriptions are read in `crates/scx-p21/src/product.rs:131` and 143 and then not passed on.

**New**

> The product's own description is read in `crates/scx-p21/src/product.rs:131` and then not passed on. The formation's description isn't read at all. Only its id is kept, as the revision.

Reason: line 143 at `3e3dc89396` is the description of the definition.

## 423, first pull request

**Old**

> **First pull request: the crate.** Move the data types of `pmi.rs` to a new base crate `scx-pmi-model`:

**New**

> **First pull request: the modules.** (Landed as #445. The maintainers decided on modules inside `scx-step` for now, see [436](https://github.com/tangency-labs/scx/issues/436#issuecomment-8047453668), decision 2.) Move the data types of `pmi.rs` to modules of their own:

Then delete the sentence "This is the cut `scx-tess-model` and `scx-cadir-model` were made with. In `layers.txt` it stands beside them and is listed under `[base]`."

## 424 and 425

**Old (424)**

> `scx-pmi-model` for the types ([423](https://github.com/tangency-labs/scx/issues/423)), `scx-step` for reading and writing.

**New (424)**

> The PMI modules in `scx-step` ([423](https://github.com/tangency-labs/scx/issues/423)) for the types, for reading and for writing.

**Old (425)**

> Types in `scx-pmi-model` ([423](https://github.com/tangency-labs/scx/issues/423)), reading and writing in `scx-step`.

**New (425)**

> Types, reading and writing in the PMI modules of `scx-step` ([423](https://github.com/tangency-labs/scx/issues/423)).

In 425, second pull request, point 5: replace "in `scx-pmi-model`" by "in the PMI modules of `scx-step`".

## 425, name of a weld sign

**Old**

> or `WLDNNN\w\w\w⩗` for a V weld

**New**

> or `WLDNNN\w\w\w⩗` for a bevel butt weld

**Old**

> | `WLDFNN\w\w\w⩗` | flag, not all around, not reversed, V weld on the arrow side |

**New**

> | `WLDFNN\w\w\w⩗` | flag, not all around, not reversed, bevel butt weld on the arrow side |

Reason: the [practice for PMI as text 1.0](https://www.mbx-if.org/home/wp-content/uploads/2024/05/rec_prac_unicode_strings_v1_20230425.pdf), section 8.8, lists U+2A57 as "Bevel Butt".

## 435, writing

**Old**

> 8. Writing the same data, edition 4 only ([422](https://github.com/tangency-labs/scx/issues/422)).

**New**

> 8. Writing the same data. It needs edition 4. If the caller names an older one, the plies are left out with a warning and the shape is written (decision 3 in [436](https://github.com/tangency-labs/scx/issues/436#issuecomment-8047453668)).

## 436, rule 3 and the table

**Old**

> 3. Standard library only, no unsafe code, no network, builds for wasm.

**New**

> 3. Our own code: standard library only, no unsafe code, no network, builds for wasm. The PRC, QIF and 3MF crates may use `flate2` and `quick-xml` (decision 1).

In the table "The work": put "not taken, see decision 6" in the last column of 432, "later, see decision 6" in the one of 433, and "outside libraries instead, see decision 1" in the one of 431. Add "(landed)" to 418, 419, 421, 422, 429 and 430.
