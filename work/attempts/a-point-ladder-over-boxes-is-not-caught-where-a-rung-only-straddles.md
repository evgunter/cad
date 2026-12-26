---
id: a-point-ladder-over-boxes-is-not-caught-where-a-rung-only-straddles
kind: issue
title: A point ladder over boxes is not caught where a rung only straddles: the straddle door knows no scalar, so the debug assertion lets the harmful case by
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`climb_agreeing::<T, …>` (`crates/geom-core/src/ladder.rs`) answers past any kept
rung at a point `T`, a poisoned margin apart. Over boxes that is wrong where a
rung's readings straddle the band: another member may decide them the other way.
Which rule holds is read from `T`, so a caller that names a point `T` and reads
over boxes would certify past an open rung.

**The debug assertion in `Held::agreed` misses that case.** It refuses a reading
in band throughout a box, and such a rung is passed by the box's own rule too.
The rung that only straddles is let by, since a point run leaves that margin as
well: `k_stats::straddle` joins two bounds of one number into an enclosure. It
was narrowed so for the panic of a rod or a pipe less a cross pin
(`a-rod-less-a-cross-pin-panics-in-debug-where-a-ring-path-search-leaves-a-box-reading`),
where the pose is right.

No caller is known to name a wrong `T`: each hands on the scalar of its own
readings. This is the check that would say so.

**Why the margin cannot say it today.** `straddle` is not told the scalar that
its bounds were read at. To mark the margin as a point's where neither bound is
over a box is wrong: `crates/topo/src/ssi/certify.rs` hands the door the two ends
of a true box, each as a plain number, and seven tests in `topo` fail so.

**The cure**: `straddle` takes the scalar's witness from its caller (a type
parameter and `T::WITNESS`), as `Indeterminate::over_ends` does in
`crates/geom-core/src/predicate.rs`, so that the margin carries the truth at every
caller, `ssi/certify.rs` included.

**Done** when the assertion refuses every reading over a box again, a fast row
has a point ladder caught over a rung that only straddles, and `climb_agreeing`'s
*Not yet* is gone.
