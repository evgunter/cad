---
id: an-l-and-bricks-union-met-with-the-l-leaves-a-loop-undecided-at-the-least-eps
kind: issue
title: The union of an L and a brick 25 eps off square, cut by the L again, leaves a section loop undecided at the least eps
status: open
opened: 2026-12-26
priority: P3
refs: [10478]
---


`A` is the L of
`crates/sweep/tests/a_divider_stands_clear_of_its_partner.rs` (`ELL`), 1 high.
`B` is a brick 0.7 × 0.6, 1 high, its corner at the L's reflex corner (1, 1)
and turned 270° + 25 ε. At ε 1.37e-12 `A ∪ B` builds and `(A ∪ B) ∩ A` refuses
`Join(SectionLoopUndecided)`. At 1e-6 and 1e-9 the same turn builds, and is
the L.

It is the one turn of the 45 that
`the_union_of_an_l_and_a_brick_meets_the_l_in_the_l` runs which refuses (270°
and 25 to 45 ε, 90° and −45 to −22 ε). That row passes the refusal over at the
least ε by its type, and prints the turns it passed over. Not traced: which
loop, and why this turn alone.

What would close it: the turn builds at the least ε, and the row passes nothing
over.
