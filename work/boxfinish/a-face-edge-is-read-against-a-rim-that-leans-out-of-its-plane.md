---
id: a-face-edge-is-read-against-a-rim-that-leans-out-of-its-plane
kind: issue
title: A face's straight edge is read against the other face's rim circle, which can lean out of its plane by the zero, and a junction is then refused in one order
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-24
---

Found and demonstrated by PR 10733's review (branch `review/rim-crossings`,
`crates/sweep/tests/rv_pegs.rs` `rv_half_collar`). Main before that PR glued these in
both orders.

**The repro.** Half a collar with a rounded top, its bore of radius `r`. In the bore
stands a T-shaped peg: a half-round nose that rides the collar's rim, and a straight bar
behind it that runs out over the collar's own circle. The peg leans by 0.8 of the zero
over `r`, so no point of its rim leaves the collar's by the zero.

| The bar's half-length | door (collar, peg) | door (peg, collar) |
|---|---|---|
| 1.5 or 5 radii | refused, in band | `Junction` |
| 40 radii | `Unrouted` | `Junction` |

Of 300 random pegs in part rings, 7 differ so. No union regressed: 60 poses, both orders.

## Why

`rim_wedge::shared_rim` returns the FIRST operand's circle, and `touch` reads both faces'
edges against it. The second face's own circle lies in that face's plane exactly. The
first's lies there within the zero over the rim, and leans out of it by more than that
farther off. A straight edge of the second face is then read against a circle tilted to
it, and `curve_pair::meet` answers a tilted pair in band, or past a limit of its meter.

## What done is

Each face's edges are read against a circle that lies in that face's plane: the one the
face itself ends on. Only the places where they cut the rim are carried to one reference,
where the two faces' cuts are compared. The half collar reads `Junction` in both orders,
at each bar. The first unit of `a-union-on-a-shared-rim-never-certifies-over-a-box`
settles that reference, and tries this.

## Closed (2026-12-24, `boxfinish/a-rims-cuts-have-an-order`)

`rim_wedge::reach_as` reads a face's edges against the circle of the face's own first edge
that rides the rim. Row: `a_bar_behind_a_leaning_rim_glues_a_junction_in_either_order`.
