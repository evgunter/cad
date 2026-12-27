---
id: a-cut-by-two-balls-near-each-other-expects-an-open-census-that-now-decides
kind: issue
title: Main red (slow): a cut by round pieces near each other expects its tool's census to stay open 2e-8 apart, and the census now decides it
status: open
opened: 2026-12-27
priority: P1
cost: E
---

`sweep`'s slow row
`a_boolean_of_overlapping_drums::a_cut_by_round_pieces_near_each_other_leaves_a_cavity_each_unless_they_kiss`
fails at `crates/sweep/tests/a_boolean_of_overlapping_drums.rs:174` with "two balls, 2e-8 apart: the
census decides it". Run on main at 788af6757ce, and in the hosted run 52111113961 of PR 11902's branch, in
the same words.

The row's premise is that the census leaves two balls 20 ε apart open, so that the cut's own reading is
what builds the two cavities. PR 11797 reads a pair less the two faces' own error, 2 ε a face, and not the sweep's pad: 20 ε less 4 ε is
past the band's 10 ε (by arithmetic, not bisected). The answer is the better one.

What the row holds has to stay held: a pair of a tool that the census leaves open is cut out as it stands, without
its union being asked. The loop stops at the first pose, so it is not known whether the ball and the
rod, and the two rods across, are still open. Done when the row poses a gap past the band that the census
still leaves open. If none is left, the cut's own direction test may be a second reader of one
question, which is then what to look at.
