---
id: one-undecided-own-pair-puts-every-copy-of-a-part-back-in-place
kind: issue
title: One undecided pair of a part's own cells puts every copy of it back to being read in place, and says nothing
status: open
opened: 2026-12-24
priority: P3
cost: M
---

The gate of a `⊔` reads a part's own pairs of cells once for all its
copies only where the part is clean (`crates/topo/src/census.rs`,
`OwnPairs`): no pair found anything and no decision escalated. One pair
that escalates puts them all back in place at every copy, even where its
answer is moot (a corner in the band of a plane, decided off the face on
it: `census::own_pairs_rows::an_own_pair_that_escalates_and_finds_nothing_is_read_in_place`).
Then 300 springs cost their 90 s again, and nothing tells the author or a
measurement why.

Whether such a pair is read at all depends on the pose. The sweeps read
only pairs whose axis-aligned boxes meet, so a U-shaped prism whose two
ends differ in height by 5e-9 m is clean square to the axes and not clean
aslant (found by the review of PR 10591).

Two ways out, neither weighed: pass by, at a copy, each pair that found
nothing and escalated at the first (it needs the copies' cells matched);
or decide a moot reading without escalating. A count of the parts read in
place, where a run's counters are read, would at least show it.
