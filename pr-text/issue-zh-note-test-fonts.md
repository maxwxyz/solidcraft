<!-- Title: Test a_zh_cn_drawings_section_label_and_title_block_print_in_chinese fails where the Chinese words need more than one fallback font -->

`cmd::drawing_view::tests::a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` in `solidcraft-engine` fails on a Linux computer whose Chinese fonts are WenQuanYi Zen Hei and Unifont.

The last check of the test looks for one text item on the sheet that starts with `除非另有说明`. The note is on the sheet and complete, but in several items: `除非`, `另`, `有`, `说`, `明：`, `线`, `性 ±0.2 `, `mm`, `，角度` and so on. So the drawing prints the note and the test does not recognise it.

My guess, not checked in the code: a text is split where the fallback font changes, and here different fonts have the glyphs. The test already returns early where no font has the script, but not for this case. Joining the items of a cell before the comparison would make the test independent of the fonts installed.

Seen on:

- a branch from `main` that does not touch drawings, Linux, each time, also when the test runs alone
- not checked on `main` itself. v0.72.0 cannot show it, because it prints this note in English.
