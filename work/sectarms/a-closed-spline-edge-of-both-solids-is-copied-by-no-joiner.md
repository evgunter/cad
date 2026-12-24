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

No operand is known to reach this: with an open spline edge the sectors
refuse first, at the edge's bend in the face glued under it
(`geom_brep::ConicBendRead::Bend`), and a closed one was not tried. It is pinned
on restated edges by
`join_ends_rows::a_closed_spline_edge_is_a_one_site_loop`.

## What it needs

On the joiner's side perhaps only the gate: `closed_edge_spec` copies the
edge's own spec, and `closed_chord_runs_forward` reads which way it runs
off the loops, not the carrier. That is read from the code and not tried.
In the join, `EdgeLoop` reads two things off a conic's parameter that a
closed spline has to give another way: that a one-site record's two germs
turn opposite ways round the loop, and a second point on it for the
reach, where a conic has its antipode.
