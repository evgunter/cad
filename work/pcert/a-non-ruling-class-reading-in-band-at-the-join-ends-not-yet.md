---
id: a-non-ruling-class-reading-in-band-at-the-join-ends-not-yet
kind: issue
title: The join's in-band class reading does not end on its own lever: 'no way through yet' off a ruling, and the regularity reading's question at the join door
status: open
opened: 2026-11-04
priority: P2
cost: M
---


## What

`crates/geom-brep/src/pcurve_cache.rs`, `chart_iso_family`: a class
reading in band comes back `IsoFamilyRefusal::Undecided` only when its
predicate is a ruling reading (`pcurve_chart_radial_moving`, the
cylinder's, or `pcurve_cone_chart_ruling`, the cone's). Any other class
gate in band (the sphere's or torus's axial, centred or meridian gate,
the cone's rim gates) falls to the last arm and comes back
`IsoFamilyRefusal::Image(harmonic_refusal(..))`, a lane choice's "not
yet".

The join consumes the reading as a structural act (D3
`[verdicts.consumers]`: "in band refuses with the decision's own
lever"), and `crates/topo/src/boolean/edge_join.rs` renders the
`Image` arm by its own ending. Measured (pcert E3, a sphere cap whose
rim's second arc is tilted 3ε off the parallel, the
`class_zero_rows` fixture at `tilt = 3ε`), both the boolean and the
join door end at a build with:

> two edges meeting at a vertex on one surface read their family off a
> chart image that did not derive: pcurve certification: ChartClass at
> sample 0 escalated: margin 2.598e-9 lies inside the ambiguity band
> (1e-9, 1e-8). There is no way through yet

The pose has a lever (move the arc onto the parallel or clearly off
it); "no way through yet" is the wrong ending for a structural act.
pcert E3 left the in-band mapping as the one-ruling-reading lane wrote
it.

## Done when

Every class gate's in-band reading reaches the join as `Undecided`, and
the join ends it on its lever.

## Merged from `the-joins-in-band-class-reading-ends-two-ways`

A ruling's class reading in band does reach the join as `Undecided`, and
the two doors then end it apart. The boolean (`JoinUndecided`'s
`ChartClass(Undecided)` arm, `crates/topo/src/boolean/edge_join.rs`) asks
the class question and gives a lever alone, which is right
(`undecided_text::the_booleans_undecided_join_ends_once`). The join door
(`JoinRefusal::write`) shares the regularity arm's text: it asks whether
the two edges are one edge, names a pole, an apex or a tangency, and
offers a tolerance, though the reading is on no size that the user chose
(`[tolerance.recourse]`). Give the join door the boolean's ending.

## Read 2026-12-26 (nothing run)

Both halves still hold. `chart_iso_family` (`geom-brep/src/pcurve_cache.rs`)
returns `IsoFamilyRefusal::Undecided` only where the cause is
`ChartClass::RadialMoving` or `ChartClass::ConeRuling`. The general-lane
arm after it takes only `undecided: None`, so every other in-band cause
falls to `IsoFamilyRefusal::Image(harmonic_refusal(..))`.

In `topo/src/boolean/edge_join.rs` the `JoinUndecided` text gives a
class reading `ISO_FAMILY_CLAUSE` with its own lever ending, while
`JoinRefusal`'s text gives it `JOIN_SUBJECT` and `JOIN_LEVER`. The first
half likely starts at the `matches!` guard in `chart_iso_family`; whether
every other `ChartClass` cause is a class gate was not checked.
