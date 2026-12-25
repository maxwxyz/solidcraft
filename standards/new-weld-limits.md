# Welds: the symbol standard also decides which acceptance limits are used

### What are you trying to do

I want ISO weld symbols on the drawing, but my customer accepts welds by AWS D1.1. Or the other way round. SolidCraft has one setting for both.

`Family::of` picks the limits from the name of the symbol standard ([`weld_tolerance.rs:28`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/crates/feature-weld/src/weld_tolerance.rs#L28)):

- a name that starts with `aws` gives the AWS D1.1 limits
- **everything else gives ISO 5817**

Three problems follow:

1. Symbols (ISO 2553, AWS A2.4) and limits (ISO 5817, AWS D1.1) are different documents. A contract can name them separately.
2. Changing the symbol style silently changes what counts as too big a gap or too much misalignment.
3. JIS Z 3021, GB/T 324 and GOST symbols are planned (#24180). With this rule they would be checked by ISO 5817 without a word.

### How you imagine it working

- **One more choice per design, "Weld limits":** `from symbols` (default), ISO 5817, AWS D1.1.
- `from symbols` works as today for ISO and AWS, so nothing changes for existing designs.
- **A symbol standard without limits of its own gives none.** The weld says "no limits chosen" and isn't judged. It never falls back to ISO.
- The weld panel and every message name the document and level that was used, for example "gap 4 mm, limit 3 mm (ISO 5817 C)".
- The quality level of a single weld stays as it is. `ISO 10042` for aluminium still works.

**Commands.** `weld.standard` also takes `limits` (`from_symbols`, `iso5817`, `aws_d1_1`). The reply lists the welds whose judgement changes. One undo step.

**Saved in the design:** one optional field, written only when it isn't `from symbols`, in one new file `crates/doc/src/format/pending/weld-limits.rs`. Older designs don't have it and read as before. The last release warns about the newer format and keeps judging by the symbols.

### How to check

- [ ] A design without the field gives the same notices as before, for ISO A, ISO B and AWS.
- [ ] ISO symbols with AWS limits: the symbol doesn't change, the limits are AWS D1.1's.
- [ ] `Family::of` for an unknown name returns no limits, and a test covers `jis_z_3021`.
- [ ] Switching the limits names the welds that are now out of tolerance. One undo restores them.

### Question for the people working on welds

Do you see symbols and limits as one choice on purpose? If yes, points 1 and 2 fall away. Point 3 still needs a fix before JIS, GB or GOST symbols are added.

### Related

Part of the "Standards" collecting issue and of #24180 (tolerances, W30, W31). #29347 set the standard per design.

Checked by reading `main` at `47d91ba1d8`. I didn't check any limit against the standards.
