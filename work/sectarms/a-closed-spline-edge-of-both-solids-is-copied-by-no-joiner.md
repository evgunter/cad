---
id: a-closed-spline-edge-of-both-solids-is-copied-by-no-joiner
kind: issue
title: A section loop along a closed spline edge of both solids refuses as a single-site loop: the joiner copies a closed circle or ellipse only
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Filed by the `sectarms/germs-order-along-a-spline-edge` lane.

## What

A germ along a spline edge of both solids is matched with the germ at the
edge's other end (`topo::boolean::join::ends_facing`). A closed edge has
one vertex, so both germs are on one record and the segment is the whole
edge. `join::site_cell` asks `chord_join::copies_closed_edge` whether the
joiner can copy it, which takes a circle or an ellipse, and the join
refuses `JoinError::SingleSiteSectionLoop`.

No operand is known to reach this. Open spline edges of two solids do
reach the join, and unite
(`one_run_rows::two_solids_unite_along_the_spline_edges_they_share`). Two
stacked drums, each one wall and one closed rim, refuse before the join
with their rims on circles as with them on splines. It is pinned on edges
restated after the reduction by
`join_ends_rows::a_closed_spline_edge_is_a_one_site_loop`.

## What it needs

On the joiner's side perhaps only the gate: `closed_edge_spec` copies the
edge's own spec, and `closed_chord_runs_forward` reads which way it runs
off the loops, not the carrier. That is read from the code and not tried.
In the join, `EdgeLoop` reads two things off a conic's parameter that a
closed spline has to give another way: that a one-site record's two germs
turn opposite ways round the loop, and a second point on it for the
reach, where a conic has its antipode.

## An operand reaches it (2026-12-29, `splice/torus-halves`)

The torus of radii 2 and 1 about `y`, cut by the plane
`x·cos 80° + y·sin 80° = 0.6`, has two closed section loops that wind round the
axis, each a clamped spline with one vertex and each half holding the other's
copy run back. `curve_pair::meet` reads each pair as one shared run. The halves'
union refuses in both orders at 1e-9, `GermEdgeCarrierUnsupported { closed: true }`:
earlier than the join, where `sectors::closed_reach` is asked. The plane
`x·cos 89° + y·sin 89° = 0.85` does the same.
