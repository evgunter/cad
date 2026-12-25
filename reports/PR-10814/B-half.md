Reviewer B, PR 10814 at 1c8515dcb3. The tip is now 7acdf2f6b8d; it adds one test in `ray_order.rs`, which I read and did not run.

**VERDICT: APPROVE-WITH-FIXES.** One fix: put back the `inside_first_by` check in `touch_arc::parts`. Without it, two faces that share material can read as not sharing. Everything else you asked about holds. If the fix is that one line plus its doc sentence, I do not need to read again before the hosted run.

**F1. MINOR, regression in this diff. `crates/topo/src/touch_arc.rs`, `parts`, the `if !shown(out - run)` line and the doc sentence "The point is in it on both curves where it is on one". DEMONSTRATED at the level of `about`, `beside` and the four-ray order; not on two built faces. Confidence high in the mechanism.**
- The sentence is false for tight edges. `holding` takes a touch when the point is in its arc on ONE curve, and `reads` passes that to `shares` with no `bend_slowly` gate.
- When the point is just outside the arc on the other curve, `run_from` to the arc's end goes nearly a whole turn round. An edge that has long parted then counts as stopping in the arc. If it ends where it meets the other carrier again, its end gap is about 0 and `beside` says `Along`.
- Pose, at ε = 1e-9: a circle of radius 9759ε and an ellipse of 3760ε by 83ε (tip radius 1.84ε). The point is 0.75ε off, by the tip. On the circle it is at 1.3752071, and the arc is [1.3599748, 1.3751993]. Both edges run on ahead to where they meet again, and stop 10 to 25ε behind the point.
- I put the four rays in order as `shares` does. Now: `Some(false)`. By distances: `Some(true)`; the two part by more than 10ε. With the dropped check: refused. The same happens with stubs from 0.02ε up to the 11 to 25ε range, and, with the short stubs, at ε = 1e-6 and 1.37e-12.
- It is rare. In 480,000 random draws, 2 poses gave a wrong `beside` that the check would have refused. Random draws through the four-ray order gave none; I had to build the stubs. Both poses have an ellipse tip of about 2 to 3ε.
- MINOR because of that rarity, but it is a silent wrong answer where the last head refused. For a row, the full numbers are printed by `X_KNOWN=1` on `x_shares_without_the_check`.
- Cost of the check: some tight readings that are right today refuse again, as on a140bd01488. No slow pair is affected.

**1. Straight corners.** All 15,114 readings are read and right. In the model's 5° grid, 20 of 362,952 pairs of corners and 6 of 5,112 single-ray questions still refuse (1,740 and 126 before), and none is wrong. The refusals I looked at have rays at exactly 60 and 150°. No body reading showed one.

**2. Surveys.**
- Model, 3 x 2e6 draws: 0 wrong. At f64 nothing is unread; boxed, 1,194,975 are unread and 3,902,305 right.
- Bodies, answer by answer against e91abdc8244 (31,976 readings): **228 newly refused (was 270)**, 93 newly answered, 7 changed, no new wrong answer. Of the 228, 65 had been right, 2 wrong, and 161 my reference does not score. 44 of the 65 are slow pairs with no pair near 60 or 120°; I did not trace each one.
- Bodies at sixths of a turn, seeds 31, 32 and 33: 0 wrong, and no disagreement between the two face orders in 33.
- Boxed directions, 50,000 boxes, ε 1e-9 and 1.37e-12: 0 denied.

**3. The dropped checks.**
- `alike` in `RayReader::of`: **not refuted.** About 165,000 slow readings, half of them with the gap at the point up to 1.9ε, were all alike, near, and in the arc on both curves; 0 wrong. Safe to drop at f64.
- `inside_first_by` in `parts`: **refuted** for `shares` (F1). It holds for the slow pairs that `RayReader::of` sends.

**4. The rest of the diff.** Nothing else in kernel code. Dropping the early return for an `Open` pair is safe: it allows no order, so the answer is still a refusal.

**NOTE, not from this diff.** Tight pairs with the point in the arc on both curves also give some wrong answers through `shares`: 52 of about 33,700 four-ray readings in one run. The check does not catch these. The poses look like the filed bug where the second conic's arc ends are feet of the first's; I did not trace each one. Worth adding to that row that it reaches `shares`.

**Ran on 1c8515dcb3:** the above, and the author's `arc_interiors`, `ray_order` and `touch_arc` rows at the three ε (53 pass at each).

**Not checked:**
- F1 on two real faces through either door;
- both dropped checks over `Interval` boxes;
- a vertex off its face's PLANE by less than ε: my offsets are all in the plane, so the case you named from the other PR is only half covered;
- the overlap and on-vertex rows, the slow rows, sweep, clippy, gates and 