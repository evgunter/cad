---
id: a-pair-in-the-band-is-refused-at-the-band-or-at-its-budget-by-the-brackets-last-digits
kind: issue
title: Two faces in the band of each other are refused at the band or at the bracket's budget by the last digits of the bracket, so the reason changes with the pose
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found while building
`how-far-a-region-runs-from-a-point-is-a-hand-written-subtraction` (2026-12-24).

`least_distance` (`crates/topo/src/clearance.rs`) refines the bracket of two
faces that share nothing until it lies in the band, stalls, or spends its
budget. `Against::after_level` calls it stalled where two levels running do not
narrow `hi - lo` (`geom_brep::descent`). For a rim held level over a plate the
lower end is right from the start (0.3 bands, to six digits) and never moves,
and the upper end is the least separation of two centre stations on their
faces, two millimetres or more. So whether the upper end falls within two levels, and
with it the refusal's reason, turns on where the first cells' centres land.

Measured on the revolved notch, its rim 0.3 bands over `P`, `P` against `stepR`:
five poses, two scalars, three ε. Reading each face's window from the chart's
own origin and not from the world's moved the windows by their last digits. The
lower end is the same or tighter in 28 of the 30. The reason changed in six,
one from the budget to the band and five the other way. Every one is refused
in the band under either reading.

**A tie broken by rounding, traced** (`narrow_faces_rows`, a dip 3 ε over its
base, turned, at `f64`; the reading that moved is `window_of`'s alone). A level
halves one cell of a pair on one axis, so the upper end falls on some levels and
ties on others: 3.5e-3, 3.5e-3, 3.5e-3, 2.5e-3, 1.77e-3, and so on, a quarter
every eight levels or so. Read from the world's origin the third of three tied
levels came out some 2e-17 lower, which counts as narrowing, so the count of
idle levels began again; the bracket walked its 4,096 pairs and ended at
(3.0e-9, 5.5e-5), five thousand bands from deciding. Read from the chart's
origin the tie at 1.77e-3 is exact, and two idle levels end it at the ninth:
`BandGap` with (3.0e-9, 1.77e-3). The faces do stand 3 ε apart, so the band is
the truer answer. The stall that gives it is no evidence for it: the upper end
was still falling.

What it costs: the reason a caller is told changes with the pose
(`BandGap` or `BracketBudget`), and the budget's 4,096 pairs are walked to learn
nothing that the first level did not say.

**Done when** a pair whose lower end is decided in the band, and whose upper end
is not coming down to it, is refused for the same reason in every pose, and
`revolved_notch_bodies::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose`
and
`narrow_faces_rows::a_face_narrower_than_the_band_is_refused_by_tier_3_or_a_distance`,
which take either reason, pin the one.
