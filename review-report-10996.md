# Review of PR 10996 (`lathe/loft-exact-wall`), at `445865dd7c`

Diffed against main `bd8aaf0daa` with PR 10888 at `cab5c47848` merged in: what
is neither's. Harness in `review-10996/`; ε 1e-9 unless said.

## Verdict: REQUEST-CHANGES

**The wall is right.** The exact form is the definition to a rounding, and no
wrong Boolean was found. What stops it is one consequence: a circle drawn as
**one arc** is now one wall closed in `u`, and most Booleans that meet its seam,
or go round it, refuse where main builds.

## MAJOR

(Draft: the runs are still going. Findings so far were sent by message.)

- **M1**: a loft of circles drawn as one arc is refused where main builds:
  sliced across (`SectionInvariant`), notched over its strut
  (`RingIslandUnread`), stacked on another from the same start
  (`SplineCrossingUnsettled`), with a one-arc hole at the joined cap, and
  beside some balls through its rim. `review_wall verbs`, `rings`, `balls` and
  `review_more stacked` hold the poses.
- **M2**: one last digit of one bulge picks the surface at the limit of degree
  (`review_more ulp`): 60, 170, 110, 60 degrees moves by 2.3e-2 in volume.

