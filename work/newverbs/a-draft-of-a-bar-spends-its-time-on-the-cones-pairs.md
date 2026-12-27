---
id: a-draft-of-a-bar-spends-its-time-on-the-cones-pairs
kind: issue
title: A draft of a round bar spends minutes on whether the cone meets the curved faces beside it
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`topo::draft_faces` drafts a round bar with a hole through it to its closed
form, and takes minutes over it. The largest single part, a quarter to a half,
is one kind of pair: the drafted cone against each of the hole's two cylinder
faces, asked of the clearance engine (`embedded`, called at the end of the interference reading in
`crates/topo/src/draft.rs`). Seconds in the engine, unoptimised, beside
another suite, of the whole row in `draft_round_walls`
(`crates/sweep/tests/`):

| row | whole | cone × held cylinder | cone × cone | cylinder × cylinder | cone × plane |
|---|---|---|---|---|---|
| `a_bar_keeps_the_hole_through_it`, one draft | 176 | 45, 4 pairs | 17, 1 pair | 8, 1 pair | 11, 4 pairs |
| `a_bar_keeps_the_thin_hole_through_it`, two drafts | 208 | 76, 8 pairs | 25, 2 pairs | 14, 2 pairs | 13, 8 pairs |
| `a_bar_keeps_the_slanted_hole_through_it`, two drafts | 384 | 172, 8 pairs | 26, 2 pairs | 20, 2 pairs | 16, 8 pairs |
| `a_bar_meets_a_flare_that_holds`, one draft | 81 | | 17, 1 pair | | 2, 1 pair |

The figures are from before `meet_in_their_edges` answered a bar's two
halves, and a flat end or a flat wall beside a round, off their edges alone. The
cone × cone pair was the bar's own two halves, or in the last row the
bar and the flare, which also spends 6 s on the flare against a plane.
The rest of each row, from 40 to 70 per cent, is outside the engine: the
marched sections, the checks of the finished body and the row's own measure of
its volume. It was not split.

This is not the pair that a spline hole's time was in, a face that holds
against another
([a draft beside a spline face](a-draft-beside-a-spline-face-takes-minutes.md)),
which `draft::stood_apart` now answers. That reading does not serve here,
since both faces of the pair changed. What might: the two faces meet along
their shared rim only, and away from it a cone within the wedge of its turn
is as far from the cylinder as the old wall was, less its travel.

A bar with a chamfer that holds is the same: 21 s and 113 s for one part of
five faces, by a slope of 0.02 and of 0.049, at opt 1 beside other work. Its rim
is traced too
([two cones about one axis](../sectcone/a-coaxial-cone-pairs-circle-is-marched.md)),
though it is a circle. A cross-bored bar took 24 to 35 s in the review of PR
11600.

## The same pair is undecided at a coarse ε

At ε = 1e-6 the thin and the slanted hole's drafts refuse as
`DraftError::InterferenceUncertified`: the engine spends its depth on the
cone and the cylinder about the rim they share (`embedded`'s `Departure`
arm). The rim is traced to within ε, and at 1e-9 and at the least ε the two
draft. The wider hole of `a_bar_keeps_the_hole_through_it` drafts at 1e-6 too.
