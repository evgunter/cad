---
id: the-one-band-torus-row-holds-a-flat-slack-where-the-window-widens-by-the-band
kind: issue
title: PR 8186 left a_one_band_torus_wall_covers_its_band red at eps 1e-6: its flat slack against a window widened by π·ε
status: closed
opened: 2026-12-06
closed: 2026-12-06
priority: P1
---


## Finding

`sweep::all a_one_band_face_covers_its_face::a_one_band_torus_wall_covers_its_band`
(`crates/sweep/tests/a_one_band_face_covers_its_face.rs`) is red on main at
`CAD_TOLERANCE_EPS=1e-6`: the cover's top stands at `0.5 + π·1e-6` against a
flat slack of `1e-6` (probe 47715629651 on main `ea6a75fa05`).

PR 8186 did this. It widens a torus face's chart window by the band's zero
width, `π·ε/ρ` radians at each end, which is `π·ε` metres round the tube, where
main had widened it by what the rows' certificates measured (about 1e-16). The
row passes at the default ε (`π·1e-9` under `1e-6`) and PR 8186's own CI did not
select it at 1e-6: its eps sweep runs the whole `sweep` suite only on a PR that
touches `geom-core`. Found by PR 8169's kernel job, which does.

## Closed in the PR that filed it

The row reads its allowance from the tolerance, `π·ε` (plus 1e-12 of rounding),
so it is tighter than before at the default ε and holds at every ε. The cover
is not over-wide: the pad is the allowance DL5.3 has the construction take.
