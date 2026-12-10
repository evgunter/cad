---
id: a-near-square-rod-minus-a-box-refuses-its-departure-in-band-since-8579
kind: issue
title: A rod tilted a few microradians off square, minus a box, refuses its subtract on curve_face_departure in band at every eps since PR 8579, where the wall and the box face cross at a right angle
status: open
opened: 2026-12-09
priority: P0
cost: M
refs: [a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure, the-turned-capped-tubes-union-refuses-a-ruling-side-its-subtract-and-intersect-part]
---


Filed by GREEN (branch `green/square-rod`) greening
`work/green/main-red-a-near-square-rod-minus-a-box-refuses-at-the-default-eps.md`.
P0: a normal verb (subtract) broken on normal geometry (a rod tilted
a fraction of a degree, cut square by a box).

## What

`sweep`'s `near_circular_sections::a_near_square_rod_minus_a_box_builds`
and `::a_turned_near_square_rod_minus_a_box_builds` (both slow set):
the disk of radius `r` about `z` extruded over `[0, r]`, turned `θ`
about `y`, minus the box `[-2r, 2r]² × [r/2, 2r]`. The box's face
`z = r/2` crosses the rod's wall at a right angle to within `θ`; the
tilts are the file's `gap_sines`/`dense_sines`, chosen (Ev, PR 5156) so
the section is the exact ellipse a hair off circular. Both rows built
at their closed-form volume before PR 8579.

Since PR 8579 (`splice/germ-plane-since-7920`) the subtract refuses
`Escalated { Coincidence(SectorSide, Moot) }` on `curve_face_departure`
at the first site each row tries, at every ε row:

| ε | row | site | margin | band |
|---|---|---|---|---|
| 1e-9 | as built | r 1e-2, sin θ 4e-6 | -4.897e-9 | (1e-9, 1e-8) |
| 1e-9 | turned | r 1, sin θ 6e-8 | -7.345e-9 | (1e-9, 1e-8) |
| 1e-6 | as built | r 1e-2, sin θ 4e-3 | -4.820e-6 | (1e-6, 1e-5) |
| 1e-6 | turned | r 1, sin θ 6e-5 | -7.343e-6 | (1e-6, 1e-5) |
| 1e-12 | as built | r 1e-2, sin θ 4e-9 | -4.897e-12 | (1e-12, 1e-11) |
| 1e-12 | turned | r 1, sin θ 6e-11 | -7.345e-12 | (1e-12, 1e-11) |

At ε 1e-6 the as-built tilt is 4 mrad (0.23°).

**Bisected** with hosted `probe.yml` on the merge's two parents:
`34ebbacc2e^1` (`a567e859fd`) builds both rows (run 48470735080),
`34ebbacc2e` (PR 8579's merge) refuses both as above (run 48470745630).
The nightly agrees: both pass on 12-06's (`277805638c`), both fail on
12-07's (`059359cd12`). The ε 1e-6 and 1e-12 readings are probe runs
48471798544 and 48472581930.

## Why it reads as a miss, not the honest gray zone

`a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure`
closed the same predicate's refusal as right because that edge lies
within the band of its partner over its whole span: the geometry itself
is tangent to within ε. Here it is not: the rod's wall and the box's
face cross transversally, and the section they share is decided
everywhere but at second order along it.

Not traced, offered as the owner's starting point: the margin is
`≈ 0.122·r·sin θ` in all four readings, which is `r·sin θ·(1 − cos φ)`
at `φ ≈ 0.50` rad, the departure from the plane `z = r/2` of the rod's
cross-section circle through the vertex where its seam ruling pierces
the box face. That circle is tangent to the box face at the vertex (its
direction there, `y`, is the section's own), so the question
"which side of the box face it leaves on" is second order by
construction and scales with the tilt, not with the parts' separation.
If the departure read is a divider's section (8579's "a divider on a
curved face has a curve behind it"), the divider there runs along the
cut ray itself, and the pre-8579 reading, which built the right body,
never needed its side.

## Reproduce

`gh workflow run probe.yml --ref <branch> -f package=sweep -f filter='test(near_circular_sections::) & test(rod_minus_a_box)' -f slow=true [-f eps=1e-6|1e-12]`,
or `cargo nextest run -p sweep --profile default -E 'test(rod_minus_a_box)'`.

## The pin

Both rows are held by `test_utils::pinned_red::row` at every ε row on
the in-band reading (`crate::common::escalation::in_band_on` on
`curve_face_departure`: margin and band, not the decision's name). The
pin goes red when the subtract builds; delete it then, and the rows'
closed-form volume checks are the acceptance.
