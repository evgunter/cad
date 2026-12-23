---
id: the-claim-doors-serve-only-a-reach-that-holds-a-cover
kind: issue
title: The claim doors refuse the Ball, Measured and Face reaches the existing sites hold, which hold no cover
status: open
opened: 2026-12-11
priority: P2
cost: M
---


Found by a review of PR 9004 (`oneround/claim-types`).

`geom_brep::claim::all_as` refuses a reach that holds no cover
(`AllRefused::NoRegion`): `Reach::Ball`, `Reach::Measured` and
`Reach::Face`, the last two built from a caller's lengths
(`boxes/reach-readme-says-no-vouched-length-but-two-variants-are-one`). Those three are what
most existing sites hold today (the carrier doors' balls, the
plane×cylinder and plane×cone face measures), and they hold no points
(`Reach::known` is empty for them), so the Some door has nothing to read
there either. `crates/geom-core/README.md` ("Float rounding", the
consumed extent) says a reach holds its region as a cover and the points
known on it; the code is not yet at that sentence.

So a site that converts onto the claims must first hold its extent as a
`Reach::Region` (a cover, with its known points placed by
`Reach::of_span` / `Reach::of_face_region`), or it refuses where it
answers today. Each converting unit counts the sites this narrows
before it lands; the variants retire with the boxes row above.
