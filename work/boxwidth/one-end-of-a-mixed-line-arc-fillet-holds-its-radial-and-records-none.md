---
id: one-end-of-a-mixed-line-arc-fillet-holds-its-radial-and-records-none
kind: issue
title: one end of a mixed line×arc fillet holds its radial (the straight leg's director turned) and records none, because radials are recorded per arc
status: open
priority: P2
cost: M
opened: 2026-12-13
---

A fillet between a straight side and a circular one (`crates/profile/src/path.rs:4964`
`resolve_arc_pending_ray_arrival`, and `arc_fillet::resolve` wherever one
side is a `SideCarrier::Ray`) puts the straight side's tangent point at
`centre − n̂(d̂)·σr` (`crates/profile/src/sugar.rs:1290`, `Leg::tangent_point`'s
straight arm): the radial there is the held director turned a quarter
away from the centre, no root, the same identity the line×line fillet
records. The circular side's tangent point is a projection
`c + spoke·(R/‖spoke‖)` whose unit no value keeps.

The arc stores `Facts::RegisteredRadialMinted` all the same, because a
radial is recorded per arc, not per end:

- `Facts::Registered { radials: [UnitVec2<T>; 2] }` takes the pair;
- `ConstructedSegment::Arc`'s `radials: Option<[UnitVec2<T>; 2]>`
  (`crates/profile/src/lib.rs:297`) is the pair or nothing, and the sweep
  places carrier ends from it;
- `geom_core::Arc2::register_radials` (`crates/geom-core/src/arc.rs:477`)
  registers the turned start radial equal to the end and the reversed
  turned end equal to the start, so one end's radial is not a fact set
  of its own.

Recording one end means an end-wise fact set in `arc.rs` (each radial's
own two facts, the turned ones only where both are held) and an
end-wise `radials` on `ConstructedSegment::Arc`, read by `sweep`'s
placed carrier ends. Measured on `boxfinish/fillet-radials`; not done
there, since it changes the geom-core fact set (BOXFINISH review of the
fillet-radials unit, item A2).

A `[held, minted]` pair inside `Facts::Registered` would keep the fact
set but break that arm's meaning, "no root, no mint": its minted half is
a quotient through a root that the registrations would state as an
axiom of the construction. So the end-wise record needs its own shape,
not a filled-in pair.
