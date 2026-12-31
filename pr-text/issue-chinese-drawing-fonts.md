# Chinese drawing text mixes two fonts when a Japanese font is also installed

### What happens

On a computer that has both a Japanese font (IPAGothic) and a Chinese font (WenQuanYi Zen Hei), the Chinese words on a drawing are cut into short pieces. Each character the Japanese font has comes from that font, the others come from the Chinese one. The general tolerances note of the part template is placed as "除非", "另", "有", "说", "明：" and so on, one piece after another, in place of whole lines.

### Steps

1. Use a Linux computer with IPAGothic, Unifont and WenQuanYi Zen Hei installed.
2. Make a cylinder.
3. Create a drawing from the ISO A3 part template with Chinese (Simplified) as its language.
4. Look at the note under "General tolerances" in the title block.

### Expected

One font that has every character of the note is used for the whole note, and its lines are placed as whole lines. The test `a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` expects that and fails on such a computer.

### What was checked

The test passes on the same computer when the IPAGothic and Unifont folders are hidden from it and only WenQuanYi Zen Hei is left. Seen on main `715a2d3e51` with an open pull request merged in that does not touch drawings, text or fonts. Not run on main alone.
