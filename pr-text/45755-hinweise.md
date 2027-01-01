# Hints on #45760

Commit: `89bfaa8e488efade58f3be92be70e3fba5f85161`

On top of `374af59ec1`, in this order:

1. `5afcb44b60d92142f814b83fb06c0359f1b65c92` merge of #45759 at `0b44d6def6`
2. `8cad5433ae2c1fd8c8da7070f6904116ba7fda7f` the fixes
3. `89bfaa8e488efade58f3be92be70e3fba5f85161` merge of #45759 at `8e666b67a9`

`2f6c125275` and `4773e952a6` are not in the history. `main` was not merged in.

## Replies

- **5115196393**: Confirmed and fixed in `8cad5433ae`: a marked face keeps its own opacity in the STEP file and takes its body's only if it has none, and `a_marked_face_keeps_its_own_opacity_in_a_step_file` fails without the fix.
- **5115196420**: Confirmed and fixed in `8cad5433ae`: the scene now carries the opacity of each face, and both the CPU and the GPU renderer draw it, with or without a mark; `a_picture_keeps_a_faces_own_opacity_with_and_without_a_mark` fails without the fix.
- **5115196449**: Added in `8cad5433ae`: the handbook and the description now say that a body or component with Show one color is written in that one color, whatever marks are inside it.
- **5115196425**: Fixed in #45759 and confirmed on the merged state here: with everything selected the way Select All does it in a large design, the view and the Browser row both offer the color for every shown body, checked by `identification_color_is_offered_for_select_all_in_a_large_design`, which sets that state on a small design.

## Beyond the hints

- Pictures ignored the opacity of a single face without a mark too, and the handbook named this as a limit. It is fixed for both cases, because the picture would still differ from the view otherwise. The sentence in `cli-reference.md` is changed to match.
- The picture saved in a design file uses the same value, with the test `a_picture_has_the_opacity_of_a_single_face`. That test was not run without the fix.

## Changed lines for the description

`pr-text/45755.md` has all of them.

Change, second bullet, added after "as in the view.":

> The exception is **Show one color**: a body or component that has it is written in that one color, whatever marks the features and parts in it have.

Change, new bullet before "The design does not change":

> - **Pictures show a see-through face as the view does.** Snapshots and the picture saved in a file drew every face at the opacity of its body, with or without a mark. They now use the face's own.

Rationale, second bullet, replaced:

> - **A marked face keeps its own opacity**, or its body's if it has none of its own, as in the view. With a mark on the whole body, every face takes the body's opacity. The name of an appearance is left out where a mark covers it, because it would name the wrong color.

Also changed: the commits and test results under Validation, picture 8 under Screenshots, and the merged commit under Integration status.

## Found on the way, not from this change

`display_opacity_stays_out_of_renders_exports_and_modelling` fails when it runs in one process with the other tests whose names hold `render`. It does so on #45759 at `8e666b67a9` too. Text: `pr-text/issue-display-opacity-test.md`.
