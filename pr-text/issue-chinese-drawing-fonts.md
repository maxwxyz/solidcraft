# Title

Chinese text on a drawing is set in a mix of Chinese and Japanese fonts

# Text

On a computer with a Chinese and a Japanese font, one Chinese sentence on a drawing can be set in both. Some characters come from the Japanese font and the others from the Chinese font. The sheet and the exported PDF and SVG all have this mix. It happens although the language of the drawing is Chinese.

The numbers and signs next to the characters change too. In the picture, "±0.2" in the first line is in the Japanese font, with wide gaps, and "0.2" in the second line is in the Chinese font.

![A Chinese and a Japanese font are installed](../pr-pictures/issue-chinese-drawing-fonts-chinese-and-japanese-font.png)

The same drawing on the same computer without the Japanese font:

![Only the Chinese font is installed](../pr-pictures/issue-chinese-drawing-fonts-chinese-font-only.png)

## Steps

1. Use a Linux computer that has the Chinese font WenQuanYi Zen Hei and the Japanese font IPA Gothic, but not Noto Sans CJK or Droid Sans Fallback.
2. Make a drawing of any part with the ISO A3 part template.
3. Open **Drawing Settings** and set the language to simplified Chinese.
4. Look at the general tolerances in the title block. They should read 除非另有说明：线性 ±0.2 mm，角度 ±0.5°。去除锐边 0.2 mm。 If they do not, type this text there.
5. Export the drawing as a PDF.

## Expected

All Chinese characters of the sentence are in one font. As the drawing is Chinese, this is the Chinese font.

## Actual

除非, 有, 明 and 性 are in IPA Gothic. 另, 说, 线, 锐 and 边 are in WenQuanYi Zen Hei, because the Japanese font does not have them.

SolidCraft knows about the mix. The drawing's status lists "Han set in IPAGothic for simplified Chinese" and "Han set in WenQuanYi Zen Hei for simplified Chinese".

It can look worse. With the pixel font GNU Unifont installed as well, the characters that IPA Gothic lacks come from Unifont, and the good Chinese font is not used at all:

![GNU Unifont is installed as well](../pr-pictures/issue-chinese-drawing-fonts-with-pixel-font.png)

## Cause

The line numbers are for `main` at d4b03cccb1.

- `fallback_faces` in `crates/sketch/src/paper_text.rs:855` asks for a font for each missing character on its own.
- `known_face` in `crates/sketch/src/fonts/fallback.rs:1034` first tries the list for the language. The list for simplified Chinese (`SIMPLIFIED_CHINESE`, line 103) has only Noto Sans CJK and Droid Sans Fallback for Linux. WenQuanYi is not in it.
- `last_resort` in the same file, line 1073, then takes for each character the first font file, in the order of the file paths, that has this character. It does not look at the language or at the font of the other characters. `opentype/ipafont-gothic` comes before `truetype/wqy`, so the Japanese font wins wherever it has the character.

A computer with a font from the list should not have this problem, because the list is tried first. This follows from the code and was not tested. Windows and macOS were not tested.

## Does the way of #37413 fit?

#37413 solved the same kind of mix for the interface. There, the text on screen decides whether the Chinese or the Japanese font comes first, for the whole window. The rule is: a character that only the Chinese font has means Chinese text.

The idea fits, one font for the whole text. The code does not fit as it is:

- It changes the order of two fonts that the interface has already loaded. A drawing has no such pair. It searches the font folders.
- It guesses the language from the text. A drawing already has a language, and `Han::of` already uses it.

Two changes would fit a drawing better:

1. In `last_resort`, look for one font that has all the missing Chinese characters of the text, and go character by character only when there is none. This also needs a rule that puts a real Chinese font before a pixel font, because Unifont has all of them too.
2. Add the WenQuanYi fonts to the list for simplified Chinese. This is small and fixes the case above, but not other fonts that are not in the list. The interface already finds these fonts, by their names (`find_chinese_font_in` in `crates/ui-egui/src/fonts.rs:900`).

## A test that fails because of this

`a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` in `crates/engine/src/cmd/drawing_view_tests.rs` fails on such a computer. It looks for the start of the sentence in one piece, but the sentence is split where the font changes. It passes when IPA Gothic is not there.

## Tested

SolidCraft 0.78.0 on Linux, built from d80e6f8311. This is `main` at d4b03cccb1 with the annotation query of #39068 merged. The font code is the same as on `main`.

The drawing was made and exported as PDF and SVG with the command line program, and the Chinese text was typed into the title block. The pictures are from the PDF. The fonts were hidden one after the other on the same computer. The steps in the window were not tried.
