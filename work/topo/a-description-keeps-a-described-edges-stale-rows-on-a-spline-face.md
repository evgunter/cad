---
id: a-description-keeps-a-described-edges-stale-rows-on-a-spline-face
kind: issue
title: set_edge_curve and kev_describing keep a certified edge's rows on a spline-chart face across a description that moves its carrier or interval
status: closed
opened: 2026-11-23
closed: 2026-12-26
priority: P0
cost: E
branch: topo/described-rows-stay-current
---

Found by the WALKS lane that made the finish complete a body's pcurve
rows (`walks/finish-completes`), sweeping the construction-state doors
for one that leaves a stale row now that no producer re-mints to close.
Found by reading; not reproduced, and nothing in the suite went red on
it.

`Body::description_rows` (`crates/topo/src/attach.rs`, `fn
description_rows`) plans a re-mint only on the faces
`Body::description_remints` selects, and that predicate excludes a
certified edge's face on a spline chart (`face_on_spline_chart`): "a
certified edge's face is left where the closed-form lane does not
reach". Both callers, `Body::set_edge_curve` (`attach.rs`, the
`set_edge_curve_certifying` body) and `Body::kev_describing`
(`crates/topo/src/euler_kill.rs`), then swap the carrier and leave that
face's rows as found. Where the description moves the edge's carrier or
interval, those rows are stated over the old ones, and the posture
table says so (`pcurves::staleness_posture`'s `Completes` variant: "A
certified edge's face on a spline chart is left as found, for the
tier-3 pass").

Under completion (`docs/DESIGN.md`, `[one-way.places]`'s at-rest
validity row: "in construction state a door keeps a stored row current
or drops it") that is a door that does neither. The finish keeps the row
and tier 3 refuses it (`RowInterval` or `Certify`) rather than the
clearing mint replacing it, so a producer that re-describes an edge of a
spline face now refuses where it used to build. The same face left
half-minted by the site mint is the other arm of the predicate
(`StoredRows::remints` false): its described halves keep their rows too.

The fix is the drop: the halves of a described certified edge whose face
the plan does not re-mint lose their rows in the door's mutation phase,
unless the description restates the stored carrier and interval
(`Body::restatement`), whose rows stay current. The finish completes
them.


## Note (2026-11-25, PR 7497)

Reached in the suite once main's single cut landed:
`two_rims_review_probes::a_ball_segment_inside_its_ball_builds_every_op`'s
ball ∪ segment goes through the Boolean's fallback, whose
`finish_output` join stage grows a kept edge through `kev_describing`
(`crates/topo/src/boolean/edge_join.rs`, `join_one`). The kept edge's
rows stood over its old interval and tier 3 refused them
(`LoopDiscontinuity`), where the old closing mint had replaced them.
That face is on a **sphere**, where `description_remints` says the
description re-mints it, so the site rows the description writes or
keeps over a grown edge can be stale off spline charts too — wider than
this row's title. The join doors now drop the rows of every face the
kept edge bounds and derive those faces whole again
(`complete_kept_faces`, in `join_all`, through
`crate::pcurves::complete_faces`). The general door, `kev_describing` /
`set_edge_curve` keeping or writing a described edge's stale face rows,
stays this row's.

## A witness on normal geometry (2026-12-25)

A loft of square sections, half-width 1, 1.4, 1 at z = 0, 1, 2, degree 2, and
a block x in [1, 3], y in [0, 0.9], z in [0.9, 3]. Their common part refuses
`ResultInvalid` at eps 1e-6, 1e-9 and 1e-12 on main (`98505a87c`): two findings
on one half-edge of the loft's wall, `RowInterval` and
`Certify { ResidualExceeded { MapResidual, sample 0 } }`. The kept piece of the
loft's top rim is described again as a chord over (0, 0.9), and the wall's row
stays over (1.0, 1.9). Hence P0. The poses are in
[the rim's row](../sectarms/a-block-whose-face-holds-part-of-a-lofts-end-rim-refuses.md).

## Closed (2026-12-26)

A door that gives an existing edge a curve drops the rows of its halves, on
every chart, with the elements of the joints beside them, where it writes the
curve (`Body::swap_edge_curve`, `StoredOver`); the site mint then writes those
it derives, and the finish the rest. A door that reads the curve off the edge
keeps them.

The sphere case of the note had a second cause. `kev_describing` planned the
grown edge's joint at the vertex the kill takes away, where the edge then
reaches a pole, and wrote a wrong element. The plan now reads each joint at the
vertex the kill leaves.

`edge_join` no longer drops the rows of a kept edge's faces. It still completes
those faces, since the Boolean carries contact records over a joined body before
the finish, and reads no record on a face with a gap.

`crates/sweep/tests/a_described_edge_leaves_no_stale_row.rs` holds both, and
the witness's volumes.
