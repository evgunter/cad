---
id: a-closed-edge-at-a-junction-is-asked-which-of-its-ends-is-there
kind: issue
title: A closed edge at a junction is asked which of its ends is there, and answers off a rounding at f64 and not at all over a box
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
pr: 10819
---

Found behind `a-union-on-a-shared-rim-never-certifies-over-a-box`, once the rim's
cuts had an order.

`topo::boolean::reduce::junction_window` was handed a point and asked which end of the
edge lay there (`ReduceUnraisedRead::JunctionWhich`): the difference of the two ends'
distances from it, read by its sign. On a closed edge both ends are at the point.

- **At `f64`** it answered "the start", for both ends, off the `2.4e-16` that `sin 2π`
  rounds to. Where the rim's centre stands a few radii off the origin that rounds away:
  the ends tied, and the union refused `JunctionEndUnread` (`Closed`).
- **Over a box** the difference holds zero, so it refused always.

In the case found the edge is the rim itself, which lies on the other face's carrier and
needs no window.

**How often**, of 60 drawn rods with a bell on the cap, 15 at each place: 0 refused about
the origin, 2 within 8 radii of it, 11 within 50 units and 14 between 50 and 400, each in
both orders.

**The cure.** An edge's carrier runs from its first vertex to its second, by the
contract on `entity::Edge`, so the reader that took the point from a vertex knows the
end. It says so, and nothing is measured. A closed edge is read past each of its ends.
The reading and the `Closed` arm are gone.

**Closed by** the rows `reduce::junction_end_rows::a_closed_rim_lies_on_the_other_face_at_each_of_its_ends`
and `a_body_on_a_rods_cap_glues_as_its_rim_reads::a_flared_body_unions_with_the_rod_off_the_origin`.
