---
id: a-closed-foots-zero-reach-enters-its-gap-as-an-unknown
kind: unit
title: A closed foot's reach of zero enters its gap as an unknown number, so over a box a point on its line or circle is undecided
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: boxfinish/an-on-carrier-gap-over-a-box
---


Carries `a-placed-copys-on-carrier-gap-reads-a-millionth-wide-where-every-member-reads-zero`
and, once it is on main,
`a-pin-whose-seam-lies-in-a-cubes-face-plane-is-undecided-over-a-box-on-its-radius`.
Both are this one cause. Measured on main `d0f565664`, ε 1e-9,
`Sym<Interval>`.

## Cause

`Foot::gap_reading` (`crates/geom/src/curves/on_carrier.rs`) decides the
gap lengthened by the foot's reach, `Margin::of(gap).less(-reach)`. A
closed foot (`Held::Model`) has no other candidate, so its reach is zero,
and the zero still goes in as a bound. `Allowance::apply`
(`crates/geom-core/src/predicate.rs`) lifts every bound with
`from_computed`, an unknown at `Sym`. The gap's own form is the zero
form; the margin's is `0 − ?`. So the identity test proves nothing, the
read door declines on the unknown, and the gap is read on the interval
computed operation by operation, first order in the box.

No foot in either row is searched: each undecided gap traced is a line's
or a circle's, in closed form.

`section_site_foot_along` (`geom_brep::pair_section`) takes the same
zero reach the same way, and is the die's next stop once the gap reads.

## Red first

`geom` `curves::on_carrier::rows::a_point_on_a_closed_kind_reads_on_over_a_box`:
no deletion needed.
