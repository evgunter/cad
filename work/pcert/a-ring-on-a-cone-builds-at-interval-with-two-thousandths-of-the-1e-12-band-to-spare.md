---
id: a-ring-on-a-cone-builds-at-interval-with-two-thousandths-of-the-1e-12-band-to-spare
kind: issue
title: A ring on a cone face builds at Interval at ε 1e-12 with 0.2% of the band to spare
status: open
opened: 2026-12-23
priority: P3
cost: M
---


`crates/sweep/tests/a_ring_on_a_cone_face.rs`,
`the_rings_volume_brackets_its_closed_form_at_the_certified_scalar` (slow
set), is green at `CAD_TOLERANCE_EPS=1e-12`, but the envelope of the
ring's `12v3` reads 9.979e-13 at `Interval` against a band zero of 1e-12.
The enclosure starts at about 0, so the reading is width and not a miss.

PR 10002 brought the row under the band, and before it the row pinned the
refusal. How the section's eccentricity is read barely moves it: the
weights tried there leave it between 9.86e-13 (the focus alone) and
1.028e-12. So the rest of the width comes from other datums, not traced.
Any change that adds a rounding to a cone section's image can red this
row, and that would not be a regression of the change's own.

## Fix

Trace `12v3`'s width to the datums it starts from, as was done for the
split cone, and tighten the widest reading.
