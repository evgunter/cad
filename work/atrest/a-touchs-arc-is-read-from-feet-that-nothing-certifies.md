---
id: a-touchs-arc-is-read-from-feet-that-nothing-certifies
kind: issue
title: A touch's arc is read from feet that nothing certifies
status: open
opened: 2026-12-25
priority: P2
---

`crates/topo/src/touch_arc.rs` takes two parameters from `geom::Foot::seed`,
which certifies nothing (its docs: a seed for a further search, never the
point's parameter):

- `Course::of_edge` (`:116`) stores the corner's foot on an edge as `at`, the
  corner's own parameter. `parts` and `holding` then prove which side of the
  arc's ends it stands on (`Parting::inside_first_by`). A search that does not
  settle hands back where it started, the middle of the edge, and a settled
  one over a box has a reach that is not passed on. A sign proved at `at` is
  then no proof for a member whose own foot stands elsewhere in that reach.
- `parts` (`:279`) measures how far an edge's end stands from the other
  carrier as the distance to that carrier at the foot. That bounds the
  distance from above (`Foot::gap`), and a positive reading of it is handed on
  as "the two have parted", which wants a bound from below.

No body that goes wrong by either is known. The corner is on the edge by the
caller's reading, and the ends are near the touch, so a settled foot is the
expected case. Found by the list of seed readers in
`crates/geom/src/curves/on_carrier/rows.rs`
(`a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`).

**Cure**: take the parameter from the span's certificate (`OnCarrier::On`'s
`t` with its `reach`) and refuse as `Undecided` where there is none, and ask
the parting of a reading that bounds the distance from below
(`Curve3::clear_by_or`).
