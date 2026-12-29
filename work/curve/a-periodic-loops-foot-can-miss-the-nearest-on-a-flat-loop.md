---
id: a-periodic-loops-foot-can-miss-the-nearest-on-a-flat-loop
kind: issue
title: "geom: a periodic spline loop flattened to a sliver can answer a foot that is not the nearest"
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by the review of PR 10265 (its F7) and run again there.
`PeriodicNurbs3::project` (`crates/geom/src/curves/periodic_nurbs.rs`)
projects onto the loop's base opening, whose search starts from one seed.
Against a scan of 4,000 points, 9,600 projections onto interpolated loops of
unit size, both ways round and from up to 0.3 off, gave 15 feet that were not
the nearest. All 15 are on loops flattened to 2% of their width, where the
two sides stand 0.04 apart and the seed can fall on the far one. Some were
asked of a point on the loop itself, and the worst foot stood 0.063 from it.
The parameter was the returned foot's own in all 9,600.

It is the seed of the clamped projection, which predates that PR; the loop
asks again only where a run stops at an end of its opening. STEP import reads
a printed edge's ends and samples through this door, where a wrong foot reads
as a gap and refuses, so what it costs there is a refusal and not a body.

**What would close it:** seed from every span whose hull comes nearer than
the best foot found, or show the answered foot nearest by such a bound. A row
scans a loop flattened to 2% densely and asks each foot to be no farther.
