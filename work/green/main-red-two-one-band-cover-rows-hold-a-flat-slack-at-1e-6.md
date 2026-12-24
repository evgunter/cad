---
id: main-red-two-one-band-cover-rows-hold-a-flat-slack-at-1e-6
kind: issue
title: main red at 1e-6: two one-band cover rows allow less slack than the band the cover widens by
status: open
opened: 2026-12-24
priority: P1
---


## Finding

At `CAD_TOLERANCE_EPS=1e-6`, on main `13e13a982` and in PR 10259's kernel job
(159036988042), two rows of
`crates/sweep/tests/a_one_band_face_covers_its_face.rs` are red:

- `a_one_band_cap_covers_from_its_rim_to_its_pole` (line 81): the north cap's
  floor is 0.499997279, its rim at 0.5, so 2.72e-6 past it;
- `a_one_band_zone_covers_between_its_rims` (line 108): 3.00e-6 and 2.51e-6
  past the rims at -0.3 and 0.6.

The rows allow a flat `SLACK`. Each overrun is `π·ε` times the rim's radius on
the unit sphere (0.866, 0.954 and 0.8), so the sphere's cover is widened by the
band's allowance in latitude. That is the shape of
`the-one-band-torus-row-holds-a-flat-slack-where-the-window-widens-by-the-band`,
closed by reading the row's allowance from the tolerance. The change that
widened the sphere's cover was not traced, nor whether the widening is meant
there as it is for the torus. All five rows of the file pass at the default ε.
