---
id: spline-trims-chain-spells-one-rows-direction-twice
kind: issue
title: spline_trim's chain reads one row's direction twice: LiftedRow::plus for its ends and walks_forward for its pieces
status: closed
opened: 2026-11-23
closed: 2026-12-23
pr: 9973
priority: P3
cost: E
---


Found by the review of BOXFINISH's iso-image unit (PR 7393, 2026-11-23).

`crates/topo/src/spline_trim.rs`, the chain builder (about line 885):
an iso row's two ends are put in its edge's forward order by
`LiftedRow::plus` (`if row.plus { [entry, exit] } else { [exit, entry] }`),
its pieces are built forward by `image_pieces`, and the run is then
reversed where `!walks_forward(body, row.half_edge)`
(`he_plus == he`). `plus` is `pcurves::is_plus(body, half_edge)`. Both
ask whether the chain walks the edge forward, through two functions.

Not checked: that the two agree on every half-edge (a closed edge whose
two half-edges are one; a seam). If they are one fact, the chain should
read it once, from the row; if they can differ, the site owes the case
where they do.

## Parked on the read door (2026-12-06)

ERROR-DESIGN E12 (Ev, PR 7852): over a box a read encloses the
value's expression, and no site is re-spelled for the box's sake. This
row schedules a re-spelling, so it waits for the door and is re-judged
with it: whether the defect is still there with the door on, and
whether what remains is the door's or the site's
(`sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`).

## Closed (2026-12-23): one fact, read once from the row

`LiftedRow::plus` is `pcurves::is_plus(body, half_edge)`, set where a
chain's row is made (`pcurves/lift.rs`), and `is_plus` is the claim's
own `he_plus == he`, the comparison `walks_forward` made: they agree on
every half-edge an edge claims, a closed edge's two included. The chain
reads `row.plus` for both and `walks_forward` is gone. No box is
involved: the read door has no part in it.
