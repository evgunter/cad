---
id: a-line-against-a-quadric-is-read-from-its-foot-and-charges-no-shift
kind: unit
title: A line against a quadric, and a ray's crossings, are read from the line's foot and charge no shift
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/line-foot
refs: [8299]
pr: 9015
closed: 2026-12-18
---


## The unit

U4 of the re-posing census (`analysis/oneround/reposing-census/units.md`
and `sites.tsv` on `oneround/reposing-census` at `a2addf0122`), under
Ev's answer on PR 8299. Twenty-seven sites: `curve_face::line_quadric`
(`Centred`'s charged readings, `over_root_slope`, `cone_roots_read`,
`line_method`), `curve_face::pose` (`discriminant`, `line_cone`'s depth
and graze), `curve_pair::pose::{route, line_line, line_conic}`, and
`topo::solid_contain` (`RayHit::pair_as`, `ray_crossings`'s
`PlaneCross` slack).

The line is read from its foot on the quadric's axis (or its nearest
point to the centre): that point is the datum and the direction the
second vector, so the quadratic's coefficients hold no `|p₀|` term and
the shift charge goes. Root slack reads plain roots on the definite arm
of the graze pose. The line router reads from the span's start.

What could newly refuse, by the census's reading and unmeasured: a far
line whose discriminant lies within the old charge of zero may land in
band where the charged reading was definite (or the reverse); a shallow
ray's two crossings order by bare `t` and no longer tie, so the `Graze`
that sent it to another ray goes and parity is checked on that class.
The lane measures both; a class of valid bodies that newly refuses is
reported to Ev before the unit lands.

Rows on other slates this re-frames, edited by the unit: `germ`'s
`the-line-wall-arm-reads-its-offset-about-a-wall-origin-far-along-the-axis`
and
`the-line-cone-depth-charge-leaves-the-lead-and-cos2-rounding-uncharged`,
`inside`'s
`line-torus-coefficients-lose-a-shallow-crossing-to-their-formation` and
`a-rays-root-rounding-reaches-its-order-but-not-its-trim-test-or-the-blocking-arms`,
`cpair`'s
`the-curve-pair-line-line-crossing-is-read-from-the-carriers-origins-uncharged`,
`onecopy`'s `the-line-router-charges-its-margins-with-world-origin-noise`.

## Tier

M. A single FULL review on Fable 5.2: formulas change, and a ray's
parity is a wrong answer if the re-posing is wrong.

## Closed

Merged as PR 9015 on 2026-12-18 (merge `01aaf811fc`, head `3d2ddca846`), over main's two reds (TESSLIE's seam-split row and SPLICE's `enclosure_mints`). The review's MAJOR was fixed by restoring main's `Moved` datum; the delta read approved with no MAJOR or MINOR. The cone stays charged; its re-posing is its own row. The delta read's NOTE 3, on main, is CPAIR's row `a-pair-of-skew-lines-that-never-meet-reads-pose-parallel`.
