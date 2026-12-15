---
id: the-ruled-pivot-lever-reads-a-planes-stand-off-from-its-stated-origin
kind: issue
title: The plane×cylinder row's pivot lever reads the plane's stand-off by hand from its stated origin
status: open
opened: 2026-12-11
priority: P2
cost: E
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
