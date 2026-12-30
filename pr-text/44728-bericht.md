# 44728: Stand

**Neuer Kopf: `bad99db2ba74a669f9180b4b6b01cd00bf0a8248`**, ein zweiter Commit direkt auf `99e80a02a3ac4e156eaa04851b068a2810dd59c9`.

Er muss vor „Ready“ auf den PR-Zweig: Die 14 neuen Texte fehlten in den Sprachen, die vollständig sein müssen (ar, he, ja, vi, zh). Ohne ihn scheitert der Test `every_complete_catalog_carries_every_english_message`. Koreanisch ist auch dabei.

Der PR-Text liegt in `pr-text/44728.md` und beschreibt den Stand mit beiden Commits.

Geprüft mit beiden Commits: 186 Tests zu Texten, Übersetzungen und Exportfenster, alle bestanden. Die übrigen Prüfungen im PR-Text liefen auf `99e80a02a3`, der zweite Commit ändert nur die Datei mit den Texten.

Die Übersetzungen folgen den Wörtern, die in den Katalogen schon stehen. Ein Muttersprachler hat sie nicht gelesen.
