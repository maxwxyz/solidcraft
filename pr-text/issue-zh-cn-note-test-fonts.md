Title: A drawing test fails where Chinese text needs more than one fallback font

`cmd::drawing_view::tests::a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` (crates/engine/src/cmd/drawing_view_tests.rs) fails on a Linux machine with WenQuanYi Zen Hei and Unifont JP installed and no Noto Sans CJK.

The note of the title block is printed in Chinese, but as several pieces, because the text is split where the fallback font changes:

`"除非", "另", "有", "说", "明：", "线", "性 ±0.2 ", "mm", ...`

The test looks for one piece that starts with `除非另有说明`, so it reports that the note is missing:

```
panicked at crates/engine/src/cmd/drawing_view_tests.rs:4656:5:
the template's note: [...]
```

**Expected:** the test passes whichever installed fonts cover the text, for example by joining the pieces of the cell before it compares.

**Steps**

1. Linux with `fonts-wqy-zenhei` and `fonts-unifont`, without Noto Sans CJK.
2. `cargo test --profile ci -p solidcraft-engine --lib a_zh_cn_drawings`

Seen on 61f7bf0e9a plus the branch for #36509, which changes no drawing or font code. Not run on 61f7bf0e9a alone.

Worth a look at the same time: the split also shows that one line of Chinese text can be drawn in several typefaces when the first fallback font lacks some of its characters.
