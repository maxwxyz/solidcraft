# 44793: Bot-Hinweis 5101581389

Commit: `7dc2468732286b585a82d14baadb96d811ea34d5`, direkt auf `572cfce56dcbfda6fbf3079d20e94ce3b687aea7`, nur auf dem Sitzungszweig `claude/amazing-pascal-vao3wl` bereitgehalten.

Der Hinweis trifft zu: Mit maskierten Zeichen in Wurzel oder Einhängepunkt wurde die Gruppe nicht gefunden, der Dateicache zählte dann wieder als belegt. `own_group` löst jetzt `\040`, `\011`, `\012` und `\134` in beiden Feldern auf, den Backslash zuletzt, damit aus `\134040` kein Leerzeichen wird.

Antwortsatz (englisch):

> Fixed in `7dc2468732`: the root and the mount point from `mountinfo` are unescaped (`\040`, `\011`, `\012`, `\134`) before they are compared, with examples for both fields.

Gelaufen: `solidcraft-host-memory` 11 bestanden; ohne die Korrektur scheitert der neue Test `a_group_is_found_under_a_mount_with_escaped_names`. Clippy mit `-D warnings` (alle Ziele der Crate) sauber, `rustfmt` gelaufen.

Nicht gelaufen: ein echter Einhängepunkt mit solchen Namen, die übrigen Crates.
