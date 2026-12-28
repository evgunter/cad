---
id: the-moved-rods-meets-answer-no-point-within-them-at-the-least-eps
kind: issue
title: At the least ε the ∩ of the cone K and a moved rod across its side builds with its volume right, and point_in_solid refuses every point inside it: its marched spline edge is uncrossable
status: open
opened: 2026-12-24
---

Found by `oneround/least-eps-rows`, reading rows pinned at 1e-12 at the
least admitted ε, 1.37e-12 (2026-12-24, one local run, `sweep` slow set).

`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`,
`a_moved_rod_crossing_a_moved_cones_side_builds_in_every_order` and
`a_moved_turned_rod_crossing_a_moved_cones_side_builds_in_every_order`,
both red there. Their pin (`escalates_at_the_finest`) wants the ruling
sweep's tangency in band; its ceiling reads `1.03e-12` and `1.13e-12`,
now under ε, so the pair builds. With the pin taken off, K first:

| run | volume, against the chords' | points |
|---|---|---|
| along z, ∪ | 2.24092515529 ± 4.8e-11, 2.24092509151 ± 1.7e-7 | 315 of 315 right |
| along z, ∩ | 0.10479735939 ± 1.8e-11, 0.10479742317 ± 1.7e-7 | 130 right, all outside; 185 refused |
| at 0.6, ∪ | 2.21700900749 ± 2.0e-11, 2.21700893068 ± 2.1e-7 | 295 of 295 right |
| at 0.6, ∩ | 0.12871350719 ± 1.5e-11, 0.12871358400 ± 2.1e-7 | 130 right, all outside; 165 refused |

Each refusal is `EdgeCarrierUnsupported { cause: Uncrossable { carrier:
Spline } }` on one face of the ∩: a limit, and no point is answered wrong.
The bodies pass tier 3. ∪ and ∩ alone took 2,076 s and 2,164 s.

**All six runs of the rod along z** were then read, by a copy of the row that
counts these refusals and goes on. Every volume is right and no point is
answered wrong. K second, ∪ and ∖ answer all 315 points. K first ∩, K first ∖
and K second ∩ each answer 130, all outside both operands, and refuse 185,
some of them outside the body. The rod at 0.6 was read for the two runs above
only.

**Both rows stand down at the least ε** for that time
(`stands_down_at_the_least_eps`), and hold at 1e-9 and 1e-6 as before. The
rod at `π/3` refuses there within seconds, on a ruling's cut
(`RulingRead::CutStraddle`), and is pinned to that.

Not read: whether the spline arc's pieces run out of depth or of budget
(`topo::region`'s `pieced_edge_hit`). The class at this ε is
`work/secttorus/a-tilted-plane-against-a-donut-refuses-ring-homing-uncrossable-at-1e-12.md`'s.

**2026-12-25:** a spline edge of more knot spans than the piece budget is read
now (`a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query`), which
refused in these words. Whether it was the cause here is not read: the rows
stand down for their time.

## Done when

Each moved rod's six runs answer every point at the least ε, in a time that a
slow row can pay, and the rows no longer stand down there.
