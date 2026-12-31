# Answers to the review notes of #44989

One sentence per note, by its comment id. All ten were right, none is rejected. The fixes are in `324300dfba`.

- **5107086873** (`crates/doc/src/eval.rs`): The measuring now lives in `solidcraft-doc` itself and there is nothing to install any more, so export, thumbnails, linked parts and the command line get the numbers too; tests are `a_kept_measurement_drives_a_later_feature` (exchange) and `a_new_process_measures_what_the_design_reads` (command line).
- **5107086880** (`crates/doc/src/params.rs`): An equation curve's own `t` or `x` no longer counts as a measurement of that name, neither for the circle check nor for what is in use or which step fails, while the start and end of its range still do; test `an_equation_curves_variable_is_no_kept_measurement`.
- **5107086887** (`crates/doc/src/params.rs`): Inputs without a name now leave the names of kept measurements free when a design is opened; test `unnamed_inputs_leave_a_kept_measurement_its_name`.
- **5107086895** (`crates/engine/src/cmd/component_extract.rs`): A used measurement taken after a linked part or a sketch that goes along now goes along too; test `extract_takes_a_used_measurement_of_a_part_that_stays_linked_here_too`.
- **5107086904** (`crates/engine/src/cmd/measurements.rs`): `parameters.list` now gives the reason in `error` when a measurement that nothing uses has no number; test `the_parameters_say_why_an_unused_measurement_has_no_number`.
- **5107086910** (`crates/engine/src/cmd/script.rs`): The script leaves out the comment and the favourite of a measured parameter together with the measurement; test `export_leaves_out_the_comment_and_favourite_of_a_measured_parameter`.
- **5107086917** (`crates/engine/src/lib.rs`): This was the same cause as 5107086873, and the setup it asks to move earlier is gone.
- **5107086925** (`crates/engine/src/lib.rs`): The values a command names are now measured after the edits that were left for it to evaluate; test `a_command_after_a_deferred_edit_reads_the_measurement_of_the_edited_design`.
- **5107086931** (`crates/ui-egui/src/kept_measurements.rs`): A measurement that is lost now but has a number at its step shows both, why it is lost and what expressions read; test `a_lost_kept_measurement_still_says_what_expressions_read`.
- **5107086940** (`crates/ui-egui/src/render_workspace_setups.rs`): The comparison now includes the kept measurements that an expression reads, but not the others, because those change no geometry and keeping one must not reset the Render settings; test `a_used_measurement_picked_again_is_another_model_source`.
