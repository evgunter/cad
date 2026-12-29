---
id: point-split-gives-an-ellipse-neither-circle-precondition
kind: issue
title: "Boolean sites read an ellipse edge through param_near with no on-carrier check, where a circle gets its foot"
status: open
opened: 2026-10-12
priority: P3
cost: M
---



Found by PR 4782's sweep (`cleave/one-carrier-reads-ellipses`), and
raised again by its review.

## What

`reduce::split_other_at_point` checks two preconditions for a `Circle`
before reading the split parameter with `Curve3::param_near` anchored
at the span's midpoint:

- the point is ON the carrier (`point_on_circle`, row
  `bool_contact_arc`);
- the span is at most a period (`bool_split_span_period`), because
  past a period the azimuth aliases by 2π and `split_edge`'s
  interiority gate cannot see it.

An `Ellipse` reaches the same `param_near` read and is asked neither.
Since PR 4782, the interior question splits boundary ellipse edges at
`OnEdge` crossings, so this path is more reachable than it was.

## Direction

Ask both of an ellipse:
- the on-carrier distance, through the boundary pre-pass's conic arm;
- the period guard, levered by the larger semi-axis.

Alternatively, state why the boundary pre-pass's `OnEdge` decision
already covers the point, and put that statement at the site.

## Slate triage (2026-10-26, CLEAVE)

- Moved to CLEAVETAIL (`work/cleavetail/`) by `git mv`, id and body unchanged: the track opened for CLEAVE's P3 and P4 tail: refusal stories, guards that cannot go red, latent soundness and hygiene. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

## Evidence (ONEHOME, PR 6327, 2026-11-02)

The circle's on-carrier check is now one foot (`Curve3::foot`): `Foot::on_carrier` decides it (rows `curve_carrier_*`, not `bool_contact_arc`, which is retired), and the foot's azimuth on the turn about the span's middle (`Span::turn_about_middle`) is the split parameter. `point_on_circle` is gone. Extending the check to an ellipse is now a widening of that `if let` to the ellipse arm, with its foot's parameter in place of `param_near`'s unit-image anomaly; the period guard the row asks for is still owed.

## Merged from boolean-param-near-sites-take-ellipse-edges-with-no-operand-reaching-them

Filed by SHELL's `shell/lofted-wall-seam` lane (PR 4117), from its
review's Q6. That PR gave `geom::Curve3::param_near` a closed-form
ELLIPSE arm (it answered `None` before). Four boolean call sites read
`None` as a refusal or a skip, so on an ellipse edge they now proceed:

- `crates/topo/src/boolean/carrier_cross.rs` — `BoundaryCrossing::Unread` on `None`;
- `crates/topo/src/boolean/reduce.rs` — the continuation test's `sampled` and `on` closures;
- `crates/topo/src/boolean/reduce.rs` — the point split's `PointSplitCarrierUnsupported`.

Each consumer gates the answer (`on` and the split re-evaluate
`eval(t)` against the point; `carrier_cross` re-checks interiority and
containment), and the arm is exact for an on-carrier point. Off the
carrier it answers the point's SCALED polar angle, not its foot, which
`on` reads as "not on" — the right verdict, by a different route.

**Unmeasured**: the review lane instrumented the ellipse arm over the
geom, topo, sweep and editor-core suites and both demo roots, and no
boolean operand reaches it. So the change is latent: no row says what
an ellipse edge does at these sites now.

### Fix

A boolean operand with an elliptical edge (a plane cut obliquely
through a cylinder) through each of the four sites, pinning what they
now answer; or a decision that the sites keep refusing ellipses, with
an explicit arm.

### Measured on a thin ellipse (2026-10-26)

From `splice/boundary-first` (PR 5768). The point split
(`reduce.rs` `split_other_at_point`) now has a row on an ellipse edge:
`spline_face_rows::a_split_of_a_thin_ellipse_lands_where_it_was_read_or_refuses`,
on `oblique_rim_wall` at `a/b ≈ 100` and `≈ 1000`, splitting at a point
half the band's zero off the carrier. Every split there refuses
`CrossingInsertion { Certification { ResidualExceeded { check: EndpointEnd } } }`:
`param_near`'s scaled polar angle names a carrier point about
`(1 + a/b)` times further off than the point, and the child's end
certification against the point catches it. So the site fails loud,
never wrong, but it refuses a point the band reads on the ellipse. The
foot's parameter (`Curve3::foot`) is the reading that holds there, as
the boundary pass's vertex reading takes it. The SPLICE boundary pass
reaches this site through `along_boundary` once a spline face's rim
edge is an ellipse.

## What is left (2026-12-24)

The period half is done: a span's turn is decided where the edge is certified (`SpanTurn`), and `Span::turn_about_middle` reads it. The on-carrier check in `split_other_at_point` is still asked of a circle alone, and an ellipse still goes through `param_near`. The fix is the ellipse's own foot (`Curve3::foot`), which also cures the thin-ellipse refusal measured above. `carrier_cross.rs` no longer reads `param_near`; it is read today in `boolean/reduce.rs`, `boolean/overlap.rs` and `boolean/fate.rs`.
