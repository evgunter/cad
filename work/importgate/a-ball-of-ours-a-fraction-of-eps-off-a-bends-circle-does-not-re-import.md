---
id: a-ball-of-ours-a-fraction-of-eps-off-a-bends-circle-does-not-re-import
kind: issue
title: A ball united with a bend, its radius a fraction of ε off the one that shares the bend's end circle, finishes and exports, and refuses to re-import: the walls' crossing stands many ε from the circle
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the review of PR 10476 (`review/PR-10476/report.md` on
`importgate/review-pipe-bends`, MINOR 2; its probe is `r76_ball_radii` in
`import-probes.patch`), and run again on that PR.

## What

`path_sweep` of a tube of 0.25 m, 1 rad on a ring of 1 m, united with a ball
centred behind the bend's start on the pipe's own line. The ball that shares
the start's circle has radius √(0.25² + behind²); these are wider by part of
ε, at ε 1e-9. Every union finishes and exports.

| behind | wider by | import | vertices apart |
|---|---|---|---|
| 100 mm | 0.3 ε | comes back | |
| 100 mm | 0.5 ε | undecided | 1.35 ε |
| 100 mm | 0.9 ε | undecided | 2.42 ε |
| 10 mm | 0.3 ε | undecided | 7.5 ε |
| 10 mm | 0.5 ε | refused | 12.5 ε |
| 10 mm | 0.9 ε | refused | 22.5 ε |

`[tolerance.boundary]` promises that these files import. The refusal says to
re-export the file or to import at a larger ε_in; the file is sound, and the
review found it refused again with the file declaring uncertainties up to 1e-4 mm.

It is no regression: none of them imported before
`geom_brep::crossing_section_circles` existed. No taper of ours was found that
reaches it, since the native union refuses one 0.3 to 0.9 ε off at half-angle
0.29.

## Why

The circle is read as shared where the ball's width at the touch is within ε
of the tube's. The walls' true crossing stands off that circle by the miss
over the sine of the angle they cross at, which is about `behind` over the
ball's radius: 2.7 times the miss at 100 mm and 25 times at 10 mm. So the
import builds the edge on a circle that the file's vertices, which are on the
true crossing, are not on.

## What would close it

The edge built on the crossing that the two walls have where the circle
stands off it by more than ε, or the vertices adopted at the resolution that
the crossing's angle gives them. The first needs the pair's section near a
stated edge, for a pair whose section the kernel marches today.

Done when the table's bodies come back with their volumes and the row's link
in `docs/DESIGN.md` is gone.
