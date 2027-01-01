# #45831, hint 5113860090: the pivot on a flat face (`from_pivot.rs`, `placed`)

**The hint is right.** With a turn on, the part went by the middle of the pivot's face instead of the pivot that Free Move shows.

- Commit: `9350c12cd1fd7999daa794133f4d12d78aed74af`, directly on `1650561ff80582b24842f28ee66bdc9740d2fdaa`, without `main`.
- Change: `side` now puts the From frame on the pivot itself, and the pick only gives the directions. The move, the point the part turns about and the arrows all read that one frame.
- Kept: a round face picked again as From goes by its axis while a turn is on, as in Align. A spot on its wall is no useful place to turn about.
- Test: `a_pivot_beside_its_faces_middle_is_what_lands_and_what_the_part_turns_about`. Before the fix it reported 56 wrong places. No existing expectation changed.

Possible answer to the comment (not posted):

> Right, with a turn on, the middle of the pivot's face landed on the destination instead of the pivot. The pivot is now the origin with and without turns, for the move, the point the part turns about and the arrows, and a new test covers it on a tilted face and a rim.
