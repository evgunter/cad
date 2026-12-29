---
id: main-red-a-site-off-the-carrier-asks-for-a-site-past-the-band-at-1e-6
kind: issue
title: main red at ε 1e-6: a chord-join row's site is 5e-6 off its carrier, inside the band there
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P2
cost: E
---


`topo`'s `chord_join::wall_ring_rows::a_site_off_the_carrier_is_at_the_seat_its_foot_is`
fails at `CAD_TOLERANCE_EPS=1e-6`, by its own premise and before any code
under test:

    crates/topo/src/chord_join/wall_ring_rows.rs:1146:5:
    the site is past the band

The site stands 5e-6 off the carrier in a component padded by 1e-5, both
written as numbers, and the band's far edge at 1e-6 is 1e-5. It passes at
1e-9. The row's file is main's own, found by `importgate/conic-cut-cones`
(PR 11714) in a run of the suite at 1e-6.

## Done when

The offset and the pad are stated in the band's own terms, and the row passes
at 1e-6, 1e-9 and 1.37e-12.

Closed as a duplicate of `work/green/main-red-a-chord-sites-fixed-offset-is-inside-the-band-at-1e-6.md`,
which was filed first and carries the work.
