---
id: main-red-two-seam-split-rows-refuse-a-side-on-the-ellipses-rounding-at-the-least-eps
kind: issue
title: Main red: two seam-split rows refuse a side on more than the ellipse's own rounding at 1.37e-12
status: closed
opened: 2026-12-29
closed: 2026-12-31
priority: P1
---

Two slow rows of
`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs`, on main at
ab736d73a7e, at ε 1.37e-12. Both stop at line 191, "a side refuses on the ellipse's
own rounding alone", with the same findings:

- `the_seam_split_census_reads_no_side_inside_out`, at φ −3.1, ψ 1e-7, L 0, sign −1;
- `a_seam_split_a_hair_off_tangency_reads_no_side_inside_out`, at
  φ 0.40434782608695663, ψ 2e-7, L 0, sign −1.

```
NotFinished { findings: [
  Pcurve { finding: Certify { half_edge: 25v1, error: ResidualExceeded { check: MapResidual, sample: 0 } } },
  EdgeIntoCornerUnparted { vertex: 7v1, edge: 2v1, face: 9v3, cause: Cross(4v1) },
  PinchCornerCrossed { face: 4v1, vertex: 7v1, edge: 2v1 } ] }
```

Each row stops at its first such pose, so how many there are is not known. What
brought it was not looked for. At 1e-9 and 1e-6 the second row passes. The first is red
at 1e-9 for another reason
(`main-red-the-seam-split-census-pins-eight-floor-stops-that-no-longer-stop`).

## Both pinned on EMBEDCORNER (2026-12-31, GREEN lane A)

Both turned at EMBEDCORNER's PR 11495, whose corner check adds a decided crossing into a
corner beside the ellipse's rounding. GREEN lane B pinned the hair-off row at the least ε
(PR 12365); lane A pins the census there too, both on
`work/embedcorner/a-rim-near-a-node-at-root-escalate-refuses-a-less-b-on-its-into-corner-bend-since-pr-11495.md`.

