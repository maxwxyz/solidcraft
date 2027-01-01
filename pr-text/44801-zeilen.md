# Check of the two test lines for #44801

Commit: `7b010f6efe6f07a8232da62d80c84a5705a95a31` (`claude/pruefung-44801-zeilen`), unchanged. Against the
state checked before, `ab6b3f0b58`, only the two lines in `crates/ui-egui/src/design_properties.rs` differ.

Result: everything passes, and the second test does check the locked control.

| Run, unit tests of `solidcraft-ui-egui` | Filter | Result |
| --- | --- | --- |
| The two tests | `the_path_identifies_a_use_but_the_override_belongs_to_the_shared_assembly`, `properties_do_not_offer_an_edit_inside_a_linked_design` | 2 passed, 0 failed |
| The area | `design_properties` | 33 passed, 0 failed |
| Counter-run, lock taken out | `design_properties` | 32 passed, 1 failed, as it should |

`solidcraft-io/trust-unknown-source` was not set: no saved model was refused without it.

## Counter-run

In `crates/ui-egui/src/design_properties/placement_bom.rs` the line `ui.add_enabled_ui(!self.linked, |ui| {` was
changed to `ui.add_enabled_ui(true, |ui| {`, in the worktree only. Then only
`properties_do_not_offer_an_edit_inside_a_linked_design` failed, at `design_properties.rs:1130`:

    assertion failed: crate::scenario::handle_at("dialog:Override:Reference").is_none()

So the click does open the list when the control is not locked. The change was taken back and not committed.

The second guard, `change()` returning nothing for a linked placement, stayed in place. The test does not choose an
entry, so it does not check that guard.

## Format

`rustfmt --check` for `design_properties.rs` and `cargo fmt --check` for `solidcraft-ui-egui`: no difference.

Not run: other tests, Clippy.
