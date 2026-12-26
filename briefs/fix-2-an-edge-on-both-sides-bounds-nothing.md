# Fixes for PR 11362, from its second review

`briefs/reports/review-2-pr-11362.md`; read it in full. Verdict: approve with fixes. The table is right, and the
rule stays. Do these beside what is left of your own list.

1. **Finding 1: mend it in the code.** Ask `one_outline` wherever the face has both poles, a pole inside or not,
   when it has two loops or more, so that no turned face that main refuses is passed. Main asked it there. With it,
   write the arms of `face_side` so that each case of the table is one arm, and "not both poles" is apart from
   "a pole inside" (style, Q7). A row for it: the slot opposite the seam, turned, read by the reader itself at a band
   where the points no longer tell (the reviewer's probe in 2e708822b6c does so). Red without the count.
   Check that no sound face with a hole and a pole inside is refused by it, over the reviewer's scenes.
2. **Finding 2**: the body names no "3ε" as the width; it gives the measured ones, and that no Boolean or import
   brought so thin a body to check 6.
3. **Finding 3**: one sentence on why `one_outline` is asked for `k ≥ 2`. If no row can hold `told`, say so in the body.
4. **Finding 4**: read faces of several loops where a corner is not told, as main does, unless that lets a
   turned one pass; else say in the body that it refuses more there, and that nothing was found that reaches it.
5. **Finding 5**: correct the tracker line of the spheroid.
6. **Style**: `PolePasses` counts corners, so name it for them, with the words beside it; `BothPoles`' message says
   which of its two causes it met, if that is a small change. The rest of the list: your judgement, one line each.
7. **`k = 2` is evidence**: a line on the row about the point search, as the review says.
8. Take the row `a_ball_with_three_corners_at_a_pole_builds` by content (29dda230bee, with 1a221c7ee7d).

A third review is not planned: I read this delta myself. The merge needs: `topo`'s two corrected rows green, the
fast sets of `topo` and `sweep` on the merged head, the ball rows, three ε for the PR's rows, clippy, gates and docs. The
hosted run gives the fast sets and ε, so do not run by hand what it runs: push, and I mark the PR ready.
