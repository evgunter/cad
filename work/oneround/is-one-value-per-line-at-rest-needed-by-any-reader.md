---
id: is-one-value-per-line-at-rest-needed-by-any-reader
kind: issue
title: Is one value per boundary line at rest needed by any reader? (one meridian stored as two values three ulps apart)
status: open
opened: 2026-12-18
priority: P3
cost: E
design: true
refs: [9588, 7991]
parent: the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps
---


The corner fork behind PR 9588 found one geometric line stored as two values. On the notched half donut (`T − P`), a torus meridian is held at `1.5707963267948966` beside a line at `1.5707963267948972`, three ulps apart.

Under PR 9588's three-way reading the body embeds anyway. PR 7991's run rule already reads a run of rows on one line as one enclosure: at `Interval` that meridian is held as `[…8957, …8974]`. So the chart does not need one value per line.

## The question

Does any reader need one value per boundary line at rest?

## Constraints

- If this is ever built, it is built at the mint: a run's line is placed once.
- It is never built as a refusal. A tier-3 refusal of adjacent rows of one line whose values differ would refuse the notched half donut itself, a notch cut on a meridian, which is natural geometry. Ev's PR 8299 condition would send such a refusal to Ev.

## Unchecked

Neither designer traced whether `…8972` comes from a separate mint of the same line. If it does not, "one value per line at rest" is the wrong fix in any case.

## A second instance, and a reader that needs it (corner fork round 5, 2026-12-18)

On the cut rod ∪ right-angle stub, mirrored (`sweep`'s
`self_intersection_proves_injectivity::a_cut_rod_and_a_right_angle_stub_are_embedded_in_every_pose`),
the production mint stores the half-cylinder's seam row at
`6.283185307179588`, two ulps past the domain's end `τ = 6.283185307179586`.
The parallels that meet that row reach the seam at `τ`. `topo::mirror`
drops every pcurve row and the finished body's `mirrored` mints them again,
so this happens to any user who mirrors a part. It breaks the README's lift
row: "an image on one end moved a whole period lies exactly on the other".
Both designers agree it is a defect in what is stored: a seam row lies
exactly on a domain end. It is not a prerequisite of the corner-readings
unit, whose extent end reads the corner's joint enclosure. The rounds are on
`analysis/design-fork/oneround-corner-readings`, round 5.

## A third instance, and what would read it (2026-12-23)

The bar on the donut (`T ∪ P`, mirrored, at `f64`) stores its seam
meridian twice: one half of the seam at `6.283185307179586`, the other at
`-2.8e-17`, which placed a turn on is the enclosure
`[6.283185307179585, 6.283185307179588]`. The walk's cut at a line's near
bound (`topo::injective::line_cut`) took that enclosure's low bound, so a
cell stopped an ulp short of the shared edge's own line and named nothing.
The cut now skips a seam: its face lies on both sides, so the cut has
nothing to stand on there.

What stays uncovered: an edge that is no seam, stored just below `0`,
beside another on the same meridian stored at `2π`. The cut would land an
ulp short of the second in the same way, and the pose would refuse. No
body measured shows it. One value per line at the mint would close it.
