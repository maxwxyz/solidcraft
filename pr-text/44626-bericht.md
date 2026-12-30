Commit `dffbf143071d1711908b0b235bc59ee60699dbfa`, direkt auf `602567986293d3b5f76ffe8e7a5a579dd4458e71`, nur vom Sitzungszweig aus erreichbar. Alle drei Hinweise treffen zu und sind behoben.

- **5098824893 (schwer):** A standard's name is now cleaned of control characters first, then trimmed and cut to 64 characters, and dropped if nothing is left; an import also keeps only names the design can hold. Tests: `a_step_file_names_the_standard_and_an_import_keeps_it_apart_from_the_components` (imports the name from the comment, saves, opens again) and `the_standard_a_file_names_is_read_in_its_own_words`.
- **5098824882:** Names are borrowed from the file, each document is read once however many references point to it, and reading stops at eight names. Test: `the_standard_a_file_names_is_read_in_its_own_words` (2000 references to one document).
- **5098824907:** Annotation Plane no longer shows a STEP file's standard once a face is picked, because the tool then makes a new plane; Datum and Frame still show it. Test: `the_step_files_standard_shows_only_for_the_plane_the_tool_uses`.

Gelaufen auf diesem Commit, alles bestanden:

- `solidcraft-kernel-solidcore`: 35 Tests zu STEP-Ausgabe und PMI-Import
- `solidcraft-engine`: 108 Tests zu Toleranzrahmen, Annotationen und PMI
- `solidcraft-ui-egui`: 106 Tests zu Annotate, Browser und Werkzeugleiste, eine Messung ist im Projekt als `ignored` markiert
- `solidcraft-doc`: 235 Tests zu Annotationen und Dateiformat
- Clippy mit `-D warnings` und allen Zielen für diese vier Crates, Formatierung der geänderten Dateien

Nicht gelaufen: die ganze Testreihe und der Web-Bau. Neue Texte, Icons oder Formatänderungen gibt es nicht.
