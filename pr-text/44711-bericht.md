# PR 44711 (#36651): Korrekturen nach Kommentar 8226391586

Commit `ab90c21dd7705c8c9a68bbd17b67f7bce9c771a8`, ein Commit direkt auf `978aa54bd3426a4af092a4719a78b1acdbb98f23`, ohne Merge von main. Er liegt auf dem Sitzungszweig `claude/trusting-keller-y506ht`, nicht auf dem Zweig des PRs. Autor und Committer sind die noreply-Adresse.

Alle fünf Hinweise treffen zu. Alle fünf sind enthalten, auch die zwei nicht verlangten: Sie waren schon fertig und klein.

## Requested

- **5098834436:** Each plane of callouts now remembers where its component stood (`feature_frame`) and is worked out again when that changed, so both planes stand at the second placement after one frame is edited; test `the_planes_of_a_component_placed_twice_stay_together_when_one_is_edited`.
- **5098834450:** The protocol now lists `features_evaluated` apart from the counts that only grow and says that it belongs to the model of the design in front, is another number in another tab and starts again after `timeline.compute_all`; text only, no test.
- **5098834446:** Triangles taken from `taken_shared_tris` now count as kept parts; `a_large_meshs_shared_vertices_are_made_ahead_of_its_first_scene` checks 0 built and 1 kept.

## Not requested, small and done

- **5098834411:** `accept_computed` now takes over `callout_edits`, so an edit computed on a copy leaves the view as it was, too; `an_edit_of_what_is_written_on_the_model_keeps_the_model_and_says_so` now covers that way as well.
- **5098834426:** The test of a late delivery now holds a finished, successful result back, opens the newer file, hands the old result over and waits for that signal instead of 300 ms; `a_cancelled_or_overtaken_step_open_leaves_the_design_and_its_view_as_they_were`.

## Two things that go a little further than the comment

- The frame is compared for planes on a face too. Their position doesn't depend on the active placement, but the dimensions on them are read in the component's frame (`sketch_frame` in `sketch_project.rs`).
- Making the other placement active now moves the planes at once, not only with the next edit. On `main` and before this commit they stayed until something was edited. The same test checks it.

## Was lief

Linux, `--profile ci`, auf genau diesem Stand:

- Die fünf Tests oben und die übrigen dieses PRs bestehen: `filtering_callouts_and_hiding_one_copy_leave_the_rest_of_a_large_file_as_it_was`, `a_warm_view_makes_little_and_keeps_only_what_it_shows`, `a_picture_begun_before_a_newer_revision_was_opened_is_thrown_away`, `shot_pictures_are_dropped_only_for_what_they_show`.
- Fenster: 943 Tests zu Ansicht, Maßen am Modell, Laden und Startseite bestehen, 10 übersprungen. 853 Tests zu Render-Arbeitsbereich, Anmerkungen, Gelenken und Dokumenten bestehen, 3 übersprungen. Einer davon, `progressive_image_controls_route_to_the_registered_host`, brach beim ersten Lauf ab, weil neben einem Build nur 63 MB Speicher frei waren. Allein wiederholt besteht er.
- Engine: 679 Tests zu Anmerkungen am Modell, Notizen, Rückgängig und Übernahme gerechneter Entwürfe bestehen, 2 übersprungen.
- Clippy mit Warnungen als Fehler ist für `solidcraft-engine` und `solidcraft-ui-egui` mit allen Zielen sauber.
- `cargo fmt` für die geänderten Dateien und `cargo xtask` lists, layers, app-geometry, mesh-decisions, ui-containers, ui-modules, maths-copies und skills bestehen.
- Gegenprobe: Drei der Korrekturen einzeln herausgenommen, die Tests gelassen. Jeder Test schlägt an seiner Stelle fehl:
  - ohne den Vergleich in `holds` stehen die beiden Ebenen nach der Bearbeitung bei y = 70 mm und y = 0 mm, erwartet sind 70 und 70, also genau der gemeldete Fehler,
  - ohne das Mitzählen ist die Zahl der behaltenen Teile 0, erwartet ist 1,
  - ohne die Übernahme von `callout_edits` meldet der Engine-Test die Bearbeitung auf der Kopie.
  Für den Test der verspäteten Lieferung gibt es keine Gegenprobe, dort ist nur der Test geändert.

## Was nicht lief

- Die vollständige Testsuite, `cargo xtask ci` und der Bau für wasm. Der Commit ändert nichts, was nur im Browser gilt.
- Neue Bilder. Zu sehen ist nur, wo die Ebenen nach dem Wechsel der Platzierung stehen; das prüft der Test in Zahlen.
