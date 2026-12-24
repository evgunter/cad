---
id: main-red-two-one-band-cover-rows-hold-a-flat-slack-at-1e-6
kind: issue
title: main red at 1e-6: two one-band cover rows allow less slack than the band the cover widens by
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-24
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

## Closed (2026-12-24): re-blessed, the allowance read from the tolerance

Closed by GREEN's lane A (PR 10312). PR 10081 (merge `f6c8ec80dd`) widened
the sphere's cover. It gave a sphere
face the one periodic chart window the torus reads, and its body says the
new cover is looser by "about `π·ε`" away from a pole. It re-pinned four
tests that held a cover to 1e-9 or 1e-6, but not these two, which pass at
the default ε. So the widening is meant, as it was for the torus. The cap's
and zone's rim checks now read the torus row's allowance, `π·ε` plus 1e-12,
from one helper the three rows share (`window_allowance`). That is tighter
than before at the default ε, and holds at every ε.
