---
id: two-lines-an-end-apart-by-more-than-two-eps-read-as-meeting
kind: issue
title: Two edges just over two tolerances apart are read as meeting at their ends, on one random draw
status: open
opened: 2026-12-29
---

`curve_pair::lines_beside_rows::every_reading_of_two_lines_holds_of_the_segments`
(`crates/geom-brep/src/curve_pair/lines_beside_rows.rs`) went red in the gate of
PR 12209 at ae5c2139888, which changes nothing under `curve_pair`. The row draws at
random, so main's gate goes red on it by chance.

At ε 1e-6 and K 10, on an L of two edges, the reading is `Ends`: they meet at their
ends. The row's own measure has them 2.00504e-6 apart, and it allows 2 ε. So either
the reading admits a pair 0.25% past what it says, or the row's allowance leaves out
what its measure or the reading rounds. Which one is not traced.

It replays with `CAD_FUZZ_SEED=0xc2ae322af0a75f4d CAD_FUZZ_EFFORT=1`.

## Done when

The seed is green for a stated reason: the reading refuses the pair, or the row's
allowance is derived.
