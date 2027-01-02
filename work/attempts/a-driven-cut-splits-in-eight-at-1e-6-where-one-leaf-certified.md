---
id: a-driven-cut-splits-in-eight-at-1e-6-where-one-leaf-certified
kind: issue
title: A driven cut takes 8 leaves at ε 1e-6, where it certified in one before main of 2026-12-29
status: open
opened: 2026-12-29
priority: P3
---

`cut_prism` with an arc for a wall and its station ±0.1 m
(`a_cut_whose_side_is_read_past_a_cylinders_edge_in_band_certifies_whole`,
`crates/editor-core/tests/a_side_read_past_an_edge_in_band_certifies_interval.rs`).
At ε 1e-6 it certified in one leaf at c10eb8b77fa, over main at 21697ef9adb. With
main at ab736d73a7e merged in it takes 8, none refused, and main itself takes 8 too
(seen with the edge 0.5 ε off the ray). At 1e-9 and at 1.37e-12 it takes one.

Driven in at most one leaf, the box stops at the cut's node on a reading that a
narrower box may settle (`Deciding { unsettled: Undecided }`). It does so with the
edge 0.5, 5, −5 and 20 ε off the ray, so the edge has no part in it. Which reading it
is, and what brought it, were not looked for. The cost is time: the leaves all
certify.
