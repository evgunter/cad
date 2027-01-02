---
id: only-convention-keeps-a-closed-spline-out-of-the-length-readers
kind: issue
title: Only convention keeps a closed spline's stored loop out of the readers meant for an edge's clamped view
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-closed-splines-length-is-read-off-its-stored-opening-not-its-own-parameter, 10069]
---

An edge on a closed spline is stored as the loop and an interval, and read
on the clamped view over that interval (`geom_brep::EdgeCurve::carrier`).
The readers take `&Curve3`, which holds either, so nothing but the caller's
choice of accessor says which they get. PR 10069 found one that
misread a loop (`geom::carrier_speed::length_hi`), and cured that function.

**The open route**, found by that PR's review. `EdgeCurve::split_specs` and
`EdgeCurve::restated_spec` copy the stored loop into a spec, and these
pass it to `must_carry_over_edge`, whose crease arm asks
`WedgeWalk::covers` for a length:

- `topo` `split.rs`, the piece's description re-asked;
- `attach.rs`, `Body::describe_at_rest`;
- `shell.rs`, the re-anchored seam;
- `boolean/edge_join.rs`, `joined_spec` (through `Piece::carrier`).

**What stops it today**, by reading and not by proof:

- A marched section loop is described `Intersection`, which the split and
  the join do not re-ask. The rule is asked of an `OnPair`, a
  `TangentIntersection`, a scaffold at rest, or a chart image that is no
  wrap.
- `reask_chart` answers `None` where both sides are one surface or either
  is a spline.
- On a tangency the rule reads no length off a loop: no contact identity
  reaches one, so it answers in band.

So it takes an edge on a loop between two analytic faces that meet at a
corner while its description says otherwise. `boolean/fate.rs`'s
`along_spec` does write a chart image on a loop, until the boolean
describes the edge again. The certificate would not catch a crease carried
wrongly there: it reads the view, but stands on its samples where the
contact is undecided. The at-rest wedge check reads the view.

**To do:** a type for an edge's carrier as it is read, which only
`EdgeCurve::carrier` and certification's restated spec hand out, or the
view taken at the head of `must_carry_over_edge`; and a body that takes
the route, or the reason that none does.

**2026-12-28 (PR 12060)**: the offset doors carry the loop now, and hand the
rule a view of it: `topo` `offset_restate.rs`, `as_read`, called in
`re_ask_on_pair`, `re_ask_chart` and `plan_reanchors`. That is one more place
where only the caller's choice keeps the loop out, and one that a view taken
at the head of `must_carry_over_edge` would retire.
