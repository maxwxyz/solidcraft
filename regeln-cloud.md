# Regeln für Cloud-Sitzungen an SolidCraft

Diese Regeln gelten zusammen mit `AGENTS.md` und den passenden Skills im Repo.

## Start
- `main` frisch von `https://github.com/tangency-labs/solidcraft.git` holen, dazu den PR-Zweig aus dem Fork `maxwxyz/solidcraft`. Darauf auf dem eigenen Sitzungszweig arbeiten.
- **Sofort pushen**, vor dem ersten Build, danach nach jedem Schritt, auch Unfertiges. Fällt die Sitzung aus, macht jemand anderes dort weiter.
- Nur auf den eigenen Sitzungszweig pushen. Kein Force-Push, kein Rebase. Keine PRs, Issues oder Kommentare schreiben, keine Labels: Das macht die Projektzentrale.
- Selbst entscheiden, nicht zurückfragen. Bei Unklarheit die sicherere Variante nehmen und im PR-Text nennen.

## Bauen und testen
- 20 GB Auslagerungsdatei anlegen, `-j 1` bei großen Crates, `CARGO_INCREMENTAL=0`, Profil `ci`, `--config 'profile.ci.package.solidcraft-engine.debug=0'`.
- Nur die Tests der geänderten Stellen, dazu Format und `cargo xtask lists`. Den vollen Lauf macht die CI. `main` nie zum Vergleich bauen.
- Fehlschläge zuerst mit `tests/KNOWN_FAILING_TESTS` vergleichen.
- Bestehende Tests nur mit Begründung ändern, dann Zeile `Test change: <Grund>` im PR-Text.
- Neue Trefferart (`Hit::…`) in `crates/ui-egui/src/pick_policy.rs` eintragen, neue Werkzeugeingabe im Ansichtsfenster in `REGISTRATIONS` in `crates/ui-egui/src/tools.rs` samt `xtask/viewport-tools-in-review.txt`. Tests mit `ctx.run_ui` brauchen `out.textures_delta.clear()`.
- Geometrie gehört nach `solidcore/`, nie in `viewport.rs`. Neue Texte nach `assets/locales/pending/<slug>.json` mit `attribution/pending/<slug>.md`. Nur Befehlsnamen in Title Case, sonst normale Schreibweise. Keine getippten Ersatzzeichen („...“, „-5“, „mm2“).
- Ein Format-Zusatz: genau eine neue Datei in `crates/doc/src/format/pending/`. Alte Designs müssen gleich aussehen und rechnen.

## Bilder
- Jede sichtbare Änderung braucht Bilder vorher und nachher, 1280 × 720 und 960 × 600, gleiches Beispiel, gleicher Blick. Nachher aus dem eigenen Bau unter Xvfb mit Software-Rendering (`--control PORT`). Vorher aus dem Release v0.73.0, falls erreichbar, sonst im PR-Text eine Zeile `BEFORE-PICTURE: <genaue Schritte>` lassen, die Zentrale macht es dann.
- Bilder als PNG in `pr-text/bilder/` ablegen und im Text mit Dateinamen nennen.

## Texte
- `pr-text/<PR-Nummer>.md` als letzter eigener Commit, auf Englisch, für Neulinge verständlich: erste Zeile `Title: …` (ohne Issue-Nummer), dann `Fixes #N` oder `Part of #N`, Change, Validation (nur was wirklich lief, mit Commit und Zahlen), Screenshots of the behavior, Integration status, `Changes a default: no` oder `yes - …`.
- In Texten für GitHub **keine Skripte, keine Shell- oder Installationsbefehle, keine Links auf Programme**. Erlaubt sind `cargo`, `git`, `solidcraft-cli` und JSON für `solidcraft-cli run`.
- Keine anderen CAD-Produkte oder Kerne nennen. PMI statt GD&T. Durchmesser als ⌀ (U+2300). Keine langen Zitate aus Normen.
- Letzte Zeile: `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
- Kein GPL-, LGPL- oder AGPL-Code, auch nicht lesen.
- Commits klein, englisch, ohne `Claude-Session:`-Zeile, mit `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.

## Schluss
Kurze Meldung auf Deutsch: Sitzungszweig, letzter Code-Commit ohne pr-text, was lief, was offen ist.
- **Unteragenten passend wählen:** Listen, Suche und Protokolle mit kleinem Modell und niedrigem Aufwand, kleine klare Korrekturen mittel, Programmierung hoch, Geometrie, Dateiformate und still falsche Ergebnisse sehr hoch. Nach zwei Fehlversuchen eine Stufe höher. Für wenige Handgriffe keinen Agenten starten.
