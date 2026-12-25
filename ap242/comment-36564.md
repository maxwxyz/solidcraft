**Two additions: exploded views and pictures inside a callout**

### Exploded views

[Alternative Shapes 1.0](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_alt_shapes_v1.pdf), chapter 8, describes a second view of an assembly: the same parts with other placements, for example exploded. The forum hasn't tested it yet. SolidCraft has exploded views (`explode.create`), and today an export drops them without a word.

They don't belong into the camera of a saved view, because the parts really have other positions. So I propose to keep them out of this issue and do them in {{new-step-part-states}}. What this issue needs to know: a saved view can belong to such a second view. If the reader finds that, it should list the view with "belongs to another arrangement of the assembly" and not show it on the normal one. Leaders would point into the air.

### Symbols and pictures in a callout

A drawn callout can hold more than lines and filled triangles:

| In the file | Proposed |
|---|---|
| Symbols defined once and placed many times (`annotation_symbol_occurrence`) | place them like lines. If one can't be read, list the callout as incomplete |
| Filled areas with a pattern | fill plain, no message |
| Text with a font from outside the file | show the text with our font and mark it as "text shown with another font" |
| A picture placed on a plane | don't show it, list the callout as incomplete. Never open a file that the record names |

**A callout with a missing part must say so.** A tolerance frame without its diameter sign reads as another requirement.

### Acceptance tests

- [ ] A callout with one line set and one unknown symbol is shown and marked as incomplete.
- [ ] A callout that names a picture file causes no file or network access.
- [ ] A saved view of an exploded arrangement is listed and not applied to the normal assembly.

**Small PRs:** the mark for incomplete callouts belongs to step 1 of the proposal. The rest can follow.
