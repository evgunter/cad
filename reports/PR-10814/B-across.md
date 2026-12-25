Reviewer B, PR 10814 at 214c7ce3123. The tip is now 5dae41d0b86; it adds one test in `ray_order.rs`, which I read and did not run.

**VERDICT: APPROVE-WITH-FIXES, and the only fix is still F1.** The new spans and `Across` are right. F1 (the `inside_first_by` check dropped from `touch_arc::parts`) is in my report on 1c8515dcb3, which may have crossed with your message. `touch_arc.rs` has not changed since, so F1 is still open at the tip. Put that check back as it was on a140bd01488, correct the doc sentence that replaced it ("The point is in it on both curves where it is on one"), and this is an APPROVE from me: start the hosted run on that head without another read, if nothing else in kernel code changes.

**1. Straight corners.**
- Bodies: 15,114 of 15,114 read and right.
- Model grid, with pairs at exactly 60 or 150° read at random as either neighbour: 0 refused and 0 wrong, of 12,696 pairs of corners at 15° and 362,952 at 5°, and of 552 and 5,112 single-ray questions. The last head refused 20 and 6 at each step.

**2. Surveys.**
- Model, 3 x 1.5e6 draws, touching rays up to 80° apart: 0 wrong. At a point nothing is unread up to 60° apart; at 80° a few are (37 in the first run). The boxed ones refuse about a fifth.
- Bodies, answer by answer against e91abdc8244 (31,976 readings): 228 newly refused, 93 newly answered, 7 changed, no new wrong answer. These are the same counts as on 1c8515dcb3.
- Bodies at sixths of a turn, seeds 31 to 33: 0 wrong, and no disagreement between the two face orders.
- Boxed directions, 50,000 boxes, ε 1e-9 and 1.37e-12: 0 denied.

**`Half` and `Across` over a box that straddles two spans.** New probe, one pair at a time: 60,000 boxed pairs, most of them near 60, 120, 143.13, 150 and 180°, with 40 members each. What the reader said was true of every member's angle, for every reading (`Across` 8,571 boxes, `Half` 5,368, `Round(None)` 9,863). No member read at a point came out `Half`, `Across` or `Open`, so those are for boxes only, as the docs say. By reading, each span is what the reader proves plus thirty degrees; 113 to 247 is 143.13 less 30, rounded outward to a whole degree by less than one.

**NOTE.** `ray_order.rs`'s module docs prove thirty degrees of slack and then say that a touch can turn thirty-six. For the part between, the argument is the model and not a proof. The docs say so, and the model holds with the new, narrower `Round(None)` as well.

**Diff.** Nothing else in kernel code from 1c8515dcb3 to the tip.

**Ran on 214c7ce3123:** the above, and the author's `arc_interiors`, `ray_order` and `touch_arc` rows at the three ε (55 pass at each). The new fifteen-degree row takes 0.11 s alone here.

**Not checked:** the author's newest row at 5dae41d0b86; the overlap, on-vertex and slow rows, sweep, clippy, gates and docs; and what my last report lists as not checked, 