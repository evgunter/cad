---
id: main-red-a-sphere-and-a-revolved-rods-shared-halves-refuse-at-the-least-eps
kind: issue
title: main red (slow set, least ε): a sphere and a revolved rod sharing two halves of their section refuse in band
status: closed
opened: 2026-12-24
closed: 2026-12-26
---

`germ_sphere_torus_placements::a_sphere_and_a_revolved_rod_sharing_two_halves_of_their_section_are_embedded`
(`crates/sweep/tests/germ_sphere_torus_placements.rs:379`, slow set) fails on
main at `dc5bffdeb8` with `CAD_TOLERANCE_EPS=1.37e-12`, the least ε:

> Refused(BandGap { predicate: "topo::ClearanceRead::SelfGap", ..,
> separation: (1.2484100829113125e-11, 1.4984333842726593e-11), .. })

It passes at 1e-9 and 1e-6. The gap read lands inside the band at this ε.
The merge that brought it in was not looked for.

Found by the NEWVERBS lane `newverbs/profile-regions` (PR 10225), which fails
with the same numbers.

## Closed

It passes on main at `2fbbdaef7aa`, at the same ε. The merge that mended it was not
looked for.
