---
id: main-red-a-ray-beside-a-moving-silhouette-edge-is-set-aside-at-the-advance-not-the-edge
kind: issue
title: Main red: a ray beside a moving silhouette edge is set aside at the advance to the moving face, not at the edge
status: closed
opened: 2026-12-20
priority: P2
cost: M
closed: 2026-12-20
pr: 9660
---


Filed by BOXFINISH's form-remainder-bound lane, running `topo`'s whole
suite on `boxfinish/form-remainder-bound`; red on main `1c29dd0c00`
alone (the lane's change switched off, then main's tree checked out).

`topo`'s
`side_reader::boxed_brick_rows::a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it`
fails at its first case (moving face 2, edge along 0, margin 0.002,
upright): the ray is set aside on face `5v1`'s
`side_at_infinity_advance`, enclosure `[−7796.06, 3.69]`, where the row
asserts it is set aside on `side_at_infinity_edge`. No wrong side is
read. The read door's first-order form gives the advance no narrowing
(its enclosure equals the value's to the last digits), so the advance
reads as wide as the plain value; when that changed on main is not
traced.

## Bisected and re-stated (2026-12-20, `boxfinish/nightly-1220`, PR 9660)

**The merge is PR 8459 (the read door, `38b58a5266`), BOXFINISH's.**
Hosted `probe.yml`, slow set, default ε: green at `a2e32723fa` (run
50618235827; only tracker and `[skip ci]` render merges lie between it
and the read door's first parent), red at `38b58a5266` (run
50618249732), at
every later first-parent merge probed and on main `984fda1259`, at the
default ε and 1e-12 alike.

**Why.** With the read door shut (`SymRules::read_door` off) every one
of the 24 rays, upright and inside out, is set aside on
`side_at_infinity_edge`, as the row asserted (48 of 48 readings,
measured). With the door open the ray's gap from the moving edge is
read on its expression. There the box's parameter cancels, as in every
member, so the gap is decided and the walk goes on to the advance,
where it is set aside. No ray reads the wrong side in either session.
The new answer is sound, and the row's premise (the gap is an
enclosure from zero up over the box) holds only with the door shut.

**Re-stated in PR 9660.** The door-shut session keeps the claim "set
aside at the edge". The door-open session asserts that no ray is set
aside at the edge, and neither session reads the wrong side. Mutant
`.or(Ok(Magnitude::Zero))` on the gap's decision in
`solid_contain::edge_meets`: **red** ("door shut … set aside at the
moving edge only with the door shut", now on the advance).

What this row says about the advance (no narrowing from the first-order
form, `[−7796.06, 3.69]`) stands as a reading of the advance. It is not
this row's red, and nothing here changes it.
