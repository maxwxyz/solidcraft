# 45002: Ursache, für die Sitzung, die es übernimmt

Aus dem Code gelesen und mit Aufrufen von `component.paste_new` nachgestellt. Es ist nichts daran geändert.

- Eine Rippe wird gegen alle Körper gebaut, die dort stehen, wo ihre Skizze gezeigt wird (`targets_as_shown(st, f, ["*"])`, `crates/doc/src/eval_more.rs`, seit #17655 mit Absicht auch gegen Körper anderer Komponenten). Die Kopie sieht deshalb das Original mit.
- **Verbunden:** `rib_tool` wählt die Seite der Wand nach dem nächsten Material in der Skizzenebene, bis zu einer Weite von zweimal `reach` + 1. Beim Original liegt in der Ebene nichts, also gilt die Vorgabe. Die Kopie findet dort die Rippe des Originals und wächst zur anderen Seite. Daher `copy geometry differs`, auch bei 100 mm Abstand.
- **Neuer Körper:** `fitted_rib_tool` schneidet die Wand an allen Körpern ab. Steht das Original an derselben Stelle, bleibt nichts übrig.
- Entlang der Normalen wird nur im Weg der Wand gesucht. Das geht deshalb gut, solange das Original nicht im Weg steht.

Mein Vorschlag war ein gespeichertes Feld an der Rippe mit den Komponenten der Originale, die sie nicht sieht. `transfer_into_copy` in `component_clone.rs` kennt die Zuordnung und könnte es füllen. Gelesen werden müsste es an jeder Stelle, die `targets_as_shown` mit `*` für eine Rippe aufruft (`eval_more.rs`, dreimal beim Muster in `eval.rs`). `edit.rs` müsste es wie `copies_keep_side` erhalten. Das braucht eine Datei in `crates/doc/src/format/pending/`. Nicht gebaut und nicht geprüft.
