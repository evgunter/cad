---
id: projected-period-gate-stands-in-for-a-winding-bound-a-spline-carrier-has-none
kind: issue
title: The projected lane's period gate is a spline image's only one-period statement, and it escalates a headroom that lies between two passing readings
status: open
opened: 2026-10-17
priority: P2
cost: M
---

Found by PCERT B2a's fix pass (PR 5244, the review's H3: "one rule").

## What is there

Every closed-form lane's image spans at most one period because its
carrier's interval does. The edge certificate decides
`interval_span_winding` for a circle, an ellipse and a spiric
(`crates/geom-brep/src/certify.rs`, `span_at_floor` and the circle arm,
refusing `CertifyError::WindingExceeded`), and each of those images'
angles advances monotonically one turn per carrier period. So the
harmonic, cone-section (focal) and spiric-wall lanes state no period
gate of their own: B2a dropped the harmonic lane's, and its fix pass the
focal and spiric-wall lanes'.

The projected lane (`crates/geom-brep/src/pcurve_cache/projected.rs`,
check 2) keeps `pcurve_azimuth_period` and its `TubePeriod` twin over the
image's swept box. It has to: its carrier is a sphere's general circle
or a spline net, and a net's parameter is no angle. The edge certificate
meters a net's span through its speed floor and bounds no winding, so a
net that winds twice around the axis over its domain would pass every
other check. For the net, this gate is the only one-period statement.

## What is owed

One rule, in one of two shapes:
- the edge certificate states a net's angular extent about a periodic
  surface's axis (a chart-side fact the edge certificate does not know
  today), and this gate goes like the others; or
- the gate stays and is named as the net's own statement. Then the
  sphere's general circle, which the edge certificate already bounds,
  stops paying for it (it reads the swept box, an enclosure, so it can
  refuse a circle whose true sweep is under a turn).

Either way the box's clearance is what is left of
`azimuth-period-gate-escalates-between-two-pass-readings`, merged below.

## Merged from `azimuth-period-gate-escalates-between-two-pass-readings` (P2, now this row's band)

The gate passes a headroom that is positive or zero and escalates one in
the band between them. Here the headroom is a swept box's clearance and
not the edge's own near-closure, so there is nothing true for the band to
say. The gate is `period_gate` over `Period::not_over` in
`crates/geom-brep/src/pcurve_cache/projected.rs`.

One pose reads it: `mesh`'s `chords::tests::spun_pair(1e-4, 0.0)` at ε
1e-12. The union refuses `Escalated { check: AzimuthPeriod }` with margin
1.25e-12 in the band (1e-12, 1e-11); the same pose spun three sixteenths
of a turn builds. PR 8331's rows pin that refusal.

If the gate stays, it must not refuse an in-band headroom; if the edge
certificate takes the statement, the escalation goes with the gate.
