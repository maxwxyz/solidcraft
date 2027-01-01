Title: Drawings: a Chinese title block mixes two fonts when a Japanese font is installed

## What happens

A drawing in Chinese (`language: zh-CN`) writes one sentence in two fonts on a Linux computer that has both a Japanese and a Chinese font (here IPAGothic and WenQuanYi Zen Hei). Each character is taken from the Japanese font where that font has it, and from another one where it doesn't.

In the template `iso-a3-part` the general tolerances note starts with 除非另有说明. It is laid out in separate pieces: 除非 / 另 / 有 / 说 / 明：. The pieces 另 and 说 are exactly the characters IPAGothic lacks.

## What should happen

One sentence in one font: the Chinese font, which has every character of it.

## How to see it

1. On Linux with IPAGothic and WenQuanYi Zen Hei installed, and no Noto Sans CJK, create a drawing with the template `iso-a3-part` and the language `zh-CN`.
2. Look at the general tolerances note in the title block.

The engine test `a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` fails on such a computer for the same reason: it expects a piece of text that starts with 除非另有说明.

## Likely cause

Not confirmed in the code. The font list for simplified Chinese in `crates/sketch/src/fonts/fallback.rs` has no WenQuanYi entry, and characters that Japanese and Chinese share seem to be looked up in the general list first, which has IPAGothic.

Seen on main `61f7bf0e9a` with changes that touch no drawing or font code. Not checked on a release.
