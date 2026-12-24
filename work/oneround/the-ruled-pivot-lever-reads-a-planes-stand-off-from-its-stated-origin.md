---
id: the-ruled-pivot-lever-reads-a-planes-stand-off-from-its-stated-origin
kind: issue
title: "ruled_pivot_lever and the section's tube bounds read a plane's stand-off from its stated origin, and the lever's cosine is a root of one less a square"
status: open
opened: 2026-12-11
priority: P2
cost: M
---



Filed by `oneround/apex-gap` (the unit
`a-planes-stand-off-from-a-point-is-its-one-posed-reading-in-every-section-arm`),
whose sweep moved every plane×carrier arm in `geom_brep::intersect` onto
the plane's one reading of a point's stand-off
(`geom_brep::PlaneSite::offset`, on `geom::plane_offset`), and left this
one hit because its file is not that unit's.

## Finding

`geom_brep::extent::Reach::ruled_pivot_lever` (`crates/geom-brep/src/extent.rs`)
forms the pivot's height over the plane by hand from the plane's stated
origin: `gap_signed = (o − q)·n`, `q` the `PlaneCylinder`'s `q`. That
height decides the plane×cylinder ruled lane (`intersect::ruled_gap`,
`pc_parallel_gap`: `r − |gap_signed|`, the plane along the axis cutting,
touching or clearing the wall) and places the rulings
(`intersect::ruled_section`, `o − n·gap_signed`). Read from an origin
stated far along the plane, its sum's terms are the size of `|o − q|` and
cancel to the gap: off by up to some `3u·|o − q|`, `7·10⁻¹³ m` from 1 km,
within an order of the zero band at ε 1e-12. The same reading posed is
`geom::plane_offset(q, n, o)`.

It is the one reason a plane×carrier arm is still handed the plane's
origin: `intersect::PlaneSite::origin` is `pub(crate)` for this reader
alone, and `PlaneCylinder` carries `q` for it.

## Settles when

`ruled_pivot_lever` reads the gap through the door, `PlaneCylinder`
holds the plane as a `PlaneSite` (its normal and its offset reading),
`PlaneSite::origin` is gone, and a row states a plane along a
cylinder's axis near tangency from 1 km along itself against the oracle
(`geom_core::exact::Expansion::difference_dot`), as
`crates/geom-brep/tests/a_plane_is_read_wherever_it_is_stated.rs` does
for the other arms. Waits on PR 8333, which edits `extent.rs`.

## Merged from the-tube-bounds-read-a-planes-stand-off-from-its-stated-origin

Filed by `oneround/apex-gap`, from its sweep for a plane's stand-off
spelled `(x − q)·n` by hand under `crates/geom-brep/src/intersect/`.

`geom_brep::intersect::section_bounds` (`Quadric::value`'s plane arm,
`(y − origin)·normal`; `crossing_sine`'s plane×cylinder, plane×sphere
and plane×cone `delta = (centre − origin)·normal`; the cone clearance's
`normal_part.dot(y − origin)`) encloses each stand-off at `Interval`
from the plane's stated origin. That is sound, so no verdict is wrong,
but a plane stated far along itself widens each enclosure by about
`u·|y − origin|` per term, about `10⁻¹³ m` from 1 km, which the tube's
sine and clearance bounds then carry. Near a pose where those bounds
are small, a far statement could leave limb 3 owed where the plane
stated near retires it. `Real::difference_dot` at `Interval` encloses
the exact stand-off of stated points (`geom::plane_offset`), with no
widening from the statement.

Not measured: whether any certified tube is lost to it today. Settles
with a row stating a plane far along itself against a near-stated one
at a pose whose bound is close to its floor, and the stand-offs read
through `geom::plane_offset`.

## Merged from ruled-pivot-levers-cosine-is-a-root-of-one-less-a-squared-sine

Found by `oneround/sine-pose`'s sweep for a sine formed as `√(1 − c²)`, which loses digits as `c` nears 1: `√(1 − (1 − η)²)` is `√(2η)` known only to about `√u` absolutely when `c` itself is rounded.

`crates/geom-brep/src/extent.rs`, `Reach::ruled_pivot_lever`: `cos = √(1 − c²)` of `c = a·n`, handed to `turn_lever` to size the ruled frame's lever. For a plane nearly square to the axis (`c` near 1) it is known only to about `√(2u)`. It sizes a lever, not a verdict, so its error reaches a decision only through that length; the census's U7 holds `turn_lever` itself.

PR 8333, which this row waited on, has landed. Priced M on 2026-12-24 with the two rows above merged in.
