---
id: the-one-band-cap-and-zone-rows-hold-a-flat-slack-where-the-window-widens-by-the-band
kind: issue
title: Two one-band sphere rows are red at eps 1e-6: a flat slack against a window widened by the band
status: open
opened: 2026-12-24
priority: P1
cost: E
---

## Finding

`sweep::all a_one_band_face_covers_its_face::a_one_band_cap_covers_from_its_rim_to_its_pole`
and `::a_one_band_zone_covers_between_its_rims`
(`crates/sweep/tests/a_one_band_face_covers_its_face.rs`) are red on main
`b9e57116db` at `CAD_TOLERANCE_EPS=1e-6`, and pass at 1e-9 and 1e-12.

A sphere face's cover passes its rim by the band's allowance in latitude,
`π·ε`, which is `π·ε·cos(latitude)` in height: 2.72e-6 at `y = 0.5` and
3.00e-6 at `y = −0.3`, as read. The rows allow a flat `SLACK` of 1e-6. Their
torus sibling had the same defect and was repaired
(`the-one-band-torus-row-holds-a-flat-slack-where-the-window-widens-by-the-band`).

## Repair shape

Read the allowance from the tolerance, as the torus row does. The cover is not
over-wide.
