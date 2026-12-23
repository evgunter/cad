---
id: check-9-lines-meet-falls-through-to-a-definite-meet-off-both-spans
kind: issue
title: check 9's lines_meet answers a definite Meet when each segment has one end reading Zero on the other's line but outside its span
status: closed
opened: 2026-10-20
priority: P1
cost: E
pr: 8862
branch: restfront/check-9-meet-off-span
closed: 2026-12-21
---


## What

`crates/topo/src/validate.rs` `lines_meet`'s fall-through `else { EdgePair::Meet }` answers a definite `Meet` when one end of each segment reads `Zero` on the other's line but lies outside the other's span. That is a contact claimed where the honest reading is `Unsure`, or `Apart` past Kε.

**Witness** (found by the FULL reviewer of PR 5492): at ε = 1e-12,
- a = (360.9480040352915, 1006.8492807060521) → (366.1870448122066, 1019.5271473318302);
- b = (366.18704481221033, 1019.5271473318414) → (367.32778902648795, 1022.9567626675529).

The exact distance is 11.86ε > Kε (K = 10). Both orders read `Meet`.

**Scope.**
- **On main**, before PR 5492, this misreading reached segments 1 m apart.
- **After PR 5492** (the one-line gap screen read first), it is confined to the screen's charge window. It is still a wrong definite answer there.

## Fix

The fall-through must not mint a definite `Meet` from in-band end readings alone. Read the ends' positions along the other's span, through `geom_core::one_line` (charged), before claiming a meeting. Where neither side is definite, the answer is `Unsure`. Add the witness as a row, red on main.

## Resolution

The witness above no longer reaches the fall-through on main: its gap
of `11.86ε` reads past the band on the gap screen (`gaps_apart`,
`ring_outer_meet_gap`), so `lines_meet` answers `Apart` there. The
fall-through still minted a `Meet` wherever that gap read in band, so
the row pinned is a new witness inside that window:
`a = (0,0)→(1,0)` and `b = (1+2⁻³⁸, 0)→(9+2⁻³⁸, 1)` at ε = 10⁻¹², `b0`
exactly on `a`'s line and `a1` `0.45ε` off `b`'s, each off the other's
span by `3.6ε`. `Meet` on main in both orders; `Unsure` now.

`lines_meet` reads each end that is Zero on the other's line against
the other's span, as a point span through `geom_core::one_line`'s
overlap, on its own row `ring_outer_meet_end`. Held is a meeting; in
band is `Unsure`; every such end definitely off its span is `Apart`.
In that last case each end lies past the band from the other segment,
by its side or by its span. Two segments that do not cross are as far
apart as their nearest end. With no end on a line, the ends straddle
both ways, a proper crossing, and `Meet` stays. Row:
`topo::validate::tests::ends_on_each_others_line_but_off_both_spans_do_not_meet`.
`profile::seg::line_line`, check 9's sibling door, already reads such
ends against the span (`touches_from` → `line_span`).

## Closed

2026-12-21: PR 8862 merged the fix and the row above
(`ends_on_each_others_line_but_off_both_spans_do_not_meet`); the row was
left at `review` after the merge and is closed at the next sitting's
pickup. The sibling read `lines-meets-point-span-arm-reads-a-deep-interior-end-by-length-not-depth`
stays open on its own row. (RESTFRONT orchestrator)
