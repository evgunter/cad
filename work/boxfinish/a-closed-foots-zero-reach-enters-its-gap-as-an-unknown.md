---
id: a-closed-foots-zero-reach-enters-its-gap-as-an-unknown
kind: unit
title: A closed foot's reach of zero enters its gap as an unknown number, so over a box a point on its line or circle is undecided
status: closed
opened: 2026-12-23
closed: 2026-12-23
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
So does `clear_of`, which `within_span` reads an open conic's stop
through, and both ends of a ray that leaves a node: a closed foot's zero
reach is subtracted there unguarded.

## Red first

`geom` `curves::on_carrier::rows::a_point_on_a_closed_kind_reads_on_over_a_box`:
no deletion needed.

## The corpus: `kitchen_sink`

Seven variables whose leaf main certifies at half-width ε/16 end
undecided on `curve_carrier_gap` with the switch deleted (the corner-gap
lane's finding). Measured on its probe over the deletion at `700b45667e`:
with either fix, the closed foot's gap or the bound read at its number,
no gap is left undecided in any of the seven. Ordinals 19, 25, 41, 43 and
62 then certify in one leaf, with that lane's one record per corner
reading (PR 9853) on too; without it they are refused as `Parted`. Ordinals 1 and 161 are left on
`a-shared-chart-areas-sign-is-undecided-at-a-sixteenth-of-the-tolerance-where-main-certifies`.

## Two PRs

1. A closed foot's gap is read alone (`Foot::gap_reading`).
2. A foot with no other candidate has no reach, by type (`None`, never a
   zero), and each reader reads it alone. A bound is read over a box at its number (`Allowance::apply`): every
   margin that carries one, `section_site_foot_along` and `clear_of`
   among them. The row closes with it.

## Closed

A closed foot has no reach, which is not a reach of zero: its gap is read
alone and proved zero where the symbols say so. A margin that does carry
a bound is read over a box at its number. Both rows this unit names read
zero; the die's pip subtracts over a box on its slide.
