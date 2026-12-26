---
id: a-seamless-band-with-a-rim-that-is-not-coaxial-refuses
kind: issue
title: step-import: a seamless cylinder or cone band whose rim is not a circle about its axis refuses
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/STEP/STI/socket/socket.stp` (ST-ACIS; US-Gov PD as asserted by NIST; sha256 `aa17cfe0a63b`)
- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/STEP/STI/nasty_cheese/nasty_cheese.stp` (ST-ACIS; US-Gov PD as asserted by NIST; sha256 `5e40c28be556`)

ACIS states a full cylinder with no seam edge. The importer adds one, but
only between rims that are circles about the axis; here a rim is a section
by something oblique or crossing. Zoo's exported robot stops here too once
its uncertainty is read (`an-untyped-uncertainty-value-refuses`).

A third file stops here since a band may hold rings
(`step-import-refuses-a-ring-the-kernel-measures`):
`usnistgov/engineering-design-models` @ `dc4ed1c352bf`,
`models/STEP/STI/mohne/mohne.stp` (sha256 `6055a001a96b`), at `#2191`.
