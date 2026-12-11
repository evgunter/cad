---
id: a-steep-ellipses-band-apart-pose-stops-at-the-merges-pcurve-span
kind: issue
title: The steep ellipse's band-apart pose (k = 10) stops at the merge's pcurve span check once its join order is freed
status: closed
closed: 2026-12-10
opened: 2026-11-10
pr: 8886
---


Found porting `join::first_pair` onto the decided argmin (`onecopy/first-pair-all-mutual`). That port frees an all-mutual round's in-band pair order, at any `K` and on conic germs.

## What

`sweep::all band_apart_partners_on_a_steep_ellipse` builds two partners `24ε` apart on a steep ellipse's flank (`crates/sweep/tests/band_apart_partners_on_a_steep_ellipse.rs`).

At `k = 10` the join's pair order reads in band (`bool_join_nearest`). Before the port, `first_pair` escalated there, because its free lane excluded conic germs. The round is all mutual, so the order is now free: the matching is the round's in any order (the theorem on `work/onecopy/an-argmin-by-decided-comparison-is-spelled-three-ways.md`).

The run then reaches the finish. All six ops (∪, ∩ and ∖, both operand orders) stop at the coplanar merge's pcurve mint:
- `Merge(Pcurve { Certify { Escalated { check: ParamSpan, predicate: "pcurve_interval_forward" } } })`;
- the margin is `3.394e-9`, the same at default ε and at `1e-12`.

That is an escalation at a real door, not a wrong body. But the pose's doc expected it to build once the pair order was fixed, and it does not.

`k = 60` is unchanged: `bool_join_arc_clear`, a coincidence of the join.

## What closing it takes

Read why the merged half-edge's pcurve span reads in band at `pcurve_interval_forward` on this pose. It may be the scale-moving door of `work/sect/a-bar-through-a-ball-refuses-at-a-door-that-moves-with-scale.md`, met one stage later, or the merge's own pcurve derivation on a short arc. Then either build the pose or name the door's limit, and move the row's `k = 10` expectation with it.

## Closed

Closed by PR 8886 (2026-12-10). The merge's pcurve span check
(`pcurve_interval_forward`, check 2 in `crates/geom-brep/src/pcurve_cache.rs`)
metered the finger's arc at the ellipse's global speed floor, its minor
semi-axis; it now meters it at `span_rate`, the speed over the span
itself (`geom::carrier_speed::speed_between`). The tier-3′ census read
the same arc at the same global floor (`pm_census_curved_speed_floor`,
`crates/topo/src/census/curved.rs`, `read`) and now reads it at
`speed_between` too. At `k = 10` every op, both orders, builds `SOUND`
at the closed form; at `k = 60` every op builds at it, and tier 3′
escalates at `curve_carrier_gap`
(`work/hone/a-steep-ellipses-twelve-band-finger-escalates-the-census-carrier-gap.md`):
`crates/sweep/tests/band_apart_partners_on_a_steep_ellipse.rs`
(`band_apart_partners_on_a_steep_ellipse_build_at_the_closed_form`), whose
closed form no longer reads the notch-top jump from the wrong side.
