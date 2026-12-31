# Three corner blend tests of `solidcraft-kernel-solidcore` fail

Seen on `a5a2ebbfa8`, Linux x86_64, with the `ci` profile (`solidcore-kernel` built with `opt-level=1` to save time; not tried with the unchanged profile). They fail the same way on the branch of #36919. Not checked: whether current `main` still has them, whether CI runs them, and which commit brought them.

| test | what it says |
|---|---|
| `blend::corner_tests::a_round_ending_in_an_earlier_round_matches_both_together` | the fillet is refused: "the fillet is larger than the faces beside its edges allow, at the edge at (57.541, -0.000, 9.327) [...] the geometry limits the radius to 2 mm" |
| `corner_g2::tests::the_box_corner_g2_patch_is_a_closed_solid_curvature_continuous_to_its_neighbours` | the body's box reaches (60.00000029, 40.00000203, 20.00000686), past the 60 x 40 x 20 mm box |
| `corner_g2::tests::a_long_setback_keeps_the_g2_patch_inside_the_box` | the patch reaches past the box by up to 1.3 µm at a set back of 12, for example |

The other 3,213 unit tests of the crate pass, 21 are ignored (run on the branch of #36919, which changes none of this code).
