Title: Test for Chinese drawing words fails where the computer's fallback font lacks some of the characters

**What happens**

`cmd::drawing_view::tests::a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` fails on a Linux computer that has WenQuanYi Zen Hei and Unifont installed, but no Noto CJK font. It fails every time, alone as well as with others.

The words are on the paper and in Chinese. The note of the title block is one line made of several pieces: "除非", "另", "有", "说", "明：", "线", "性 ±0.2 ", and so on. The test looks for one piece that starts with "除非另有说明" and finds none.

**Steps**

1. A Linux computer with the fonts named above.
2. `cargo test -p solidcraft-engine --lib a_zh_cn_drawings_section_label_and_title_block_print_in_chinese`

**Expected**

The test passes when all of the note is printed in Chinese, however many fonts it takes. It already lets a computer pass that has no font for the script at all.

**Actual**

`the template's note: ["1", "1", …, "General tolerances", "除非", "另", "有", "说", "明：", "线", "性 ±0.2 ", "mm", "，角度", "±0.5°", "。去除", "锐边 0.2 ", "mm", "。", "Projection", …]`, at `crates/engine/src/cmd/drawing_view_tests.rs:4656`.

**Likely cause**

Not checked in detail: a line is split into one piece for each font that is used, and here the characters of one sentence come from more than one font. The test could join the pieces of a cell before it compares them. Whether one sentence should be printed in a mix of fonts is a separate question; #24602 asks for a choice of font by script.

**Commits**

Seen on two branches with unrelated changes, one of them started from main `4ef038ed4f`.
