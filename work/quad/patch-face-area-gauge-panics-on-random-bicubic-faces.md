---
id: patch-face-area-gauge-panics-on-random-bicubic-faces
kind: issue
title: nurbs_patch_face trips the A2 area-gauge debug_assert on 2 of 200 random bicubic faces instead of returning a typed answer
status: open
opened: 2026-10-10
priority: P2
cost: M
---

Found by the NURBS delta review of PR 4485 (probes on
`nurbs/review-4485-delta2-a7c3`, `probes/review-4485-delta2/`). It is
the same on main, on `c5d1c7ae` and on `2ac0994f80`, so it predates
that PR.

`nurbs_patch_face` on random bicubic faces, with a caller-supplied
perimeter below the true one, panics on 2 of 200 faces in a debug build.
The panic is at `debug_assert_area_gauge`
(`crates/geom-brep/src/props/quad/`, called at `:3583` and
`:3906`). It does not return a certified area or a typed refusal.

A caller's input reaching a panic at a public door is a D9 defect.
Either the gauge's denominator must not trust a short caller perimeter,
or the door must refuse that perimeter typed. The first step is to
decide which by reading `area_gauge_denominator` against the probe.

Moved from QUADTAIL to QUAD on 2026-11-20, by `git mv`, when QUADTAIL merged into QUAD: QUADTAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one QUAD carries.

## 2026-12-24 (tracker clean-up)

The first step above is answered. `area_gauge_denominator` takes the larger
of the caller's perimeter and the certified chord bound, so a short caller
perimeter no longer decides, and its docs say that a fire is never an
artifact of the denominator. What is open is the area rule on those two
faces: `an-integral-patch-with-knots-hugging-its-edges-trips-the-area-gauge`
closed a tripwire of this kind on 2026-10-27, where `range_hull` leaked a
neighbouring span into a cell's hull. Re-run the 200-face probe first, and
close this row if both now pass.
