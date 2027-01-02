---
id: root-slack-meter-reads-an-interval-root-at-its-whole-width
kind: issue
title: The subdivision's root-slack meter reads an Interval root over its whole enclosure, so the dependency problem refuses about a quarter of the Interval lane's correct shallow-crossing answers
status: closed
opened: 2026-10-08
priority: P3
cost: M
closed: 2027-01-02
refs: [circle-torus-certifies-shallow-roots-off-by-more-than-the-band, root-slack-meters-roots-outside-the-arc]
---



Found by the lane that gave the circle × torus door its root-slack
meter (`circle-torus-certifies-shallow-roots-off-by-more-than-the-band`).

## What

`circle_roots::certified_subdivision` meters a located root's slack
from `RootSlack::residual` read AT the root. On the `Interval` lane the
root is the bisection's enclosure, and the meter's reading
(`geom_brep::conic_torus_implicit`, `conic_quadric_residual`,
`conic_torus_residual`, `conic_cone_residual`) is evaluated over that
whole enclosure: `sin`/`cos` of an interval, then the point, the axial
split and the squares, each widened by the dependency problem. The
reading's width is then about `|∇F|·|C′|·w` for an enclosure `w`
radians wide, not the slope ALONG the carrier times `w`; at a shallow
crossing the two differ by the ratio the meter divides by, and the
slack reads past `ε`.

## Measured

On the circle × torus measurement set (9,000 poses × 3 ε, exact
oracle), the meter newly refuses on the `Interval` lane 1,193 of 4,804
correct answers at `ε = 1e-12`, 1,134 of 5,130 at `1e-9` and 11 of
2,655 at `1e-6`. None of them was wrong: the lane's enclosures held
the truth on every pose before the meter.

## What would close it

Read the meter's residual in a centred form: at a point of the
enclosure, plus the slope times the enclosure's half-width — which
needs a point of an enclosure in generic code, a seam `Bounds` does
not offer the funnel (`geom_core::real::bounds_allowlist`). Or
measure that the `Interval` lane's enclosure of the root already IS
the slack the caller decides on, and say where the meter is owed only
the `f64` lane's. Either is a design question on the scalar seam, not
a local fix.

Moved from GERMCERT to GERM on 2026-11-02, by `git mv`, when GERMCERT merged into GERM: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so GERM, GERMCERT, ROOTS and APEX came in under one budget.

## 2026-12-24: what is left

The measured case is gone: the circle × torus walk carries no slack meter since PR 9591. The meter is left on the cone's half-angle ladder (`conic_quadric.rs`, `ConeRootSlack`), where the `Interval` cost is unmeasured. Its re-posing (`work/oneround/`) retires the meter, so close this with it.

## Closed 2027-01-02

The half-angle walk asks no root how near it lies along the conic, on either lane, so the meter is gone from every walk. On 1,200 conics that nearly lie on a cone of slope 6, the `Interval` lane's refusals fall from 719 to 572 at ε 1e-9, and from 1,196 to 701 at the least ε, and its count of meetings is `f64`'s wherever both answer.

`ConeRootSlack` is still read at a root through the apex, which no walk places. `work/oneround/a-deflated-root-and-a-lines-cone-root-are-still-refused-for-their-place-along-the-curve.md` is that.
