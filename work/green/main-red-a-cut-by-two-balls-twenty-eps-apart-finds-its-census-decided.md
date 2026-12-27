---
id: main-red-a-cut-by-two-balls-twenty-eps-apart-finds-its-census-decided
kind: issue
title: Main red: the row of a cut by round pieces near each other wants two balls 20 ε apart left undecided, and the census decides them
status: open
opened: 2026-12-27
priority: P1
cost: E
---


`sweep::all a_boolean_of_overlapping_drums::a_cut_by_round_pieces_near_each_other_leaves_a_cavity_each_unless_they_kiss`
(slow set, `crates/sweep/tests/a_boolean_of_overlapping_drums.rs:174`), at the
default ε:

    two balls, 2e-8 apart: the census decides it

Red at `d7c4d66139c` (hosted run 52117143502) and on `ea64486b4f9`'s tree
(local), 2026-12-27. The row came to main that morning (`fd282b4e8cc`), and
the nightly of 05:23Z is older. It asserts that the assembled tool has a finding
for the pair before it cuts by it. The census now has none for two balls 20 ε
apart, which is the better answer, and the row's premise is stale. Not bisected:
which merge of the 26th or 27th decides it. The kissing pairs, and the two other
pairs at 20 ε, come after the assertion and were not reached.
