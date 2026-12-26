# Mend PR 11325 (P1): a region is the whole torus only where its rim says so

Branch `scalar/a-torus-face-whose-loop-passes-a-wrap-edge-twice-has-a-cover`, head
`a414f9c613c`. **Not to be merged as it is.** Read in full
`briefs/reports/review-pr-11325.md`, and the note at the top of the PR's body.

**The fault.** `torus_region_cover` takes a remainder that reads zero for "no gap". That
remainder is a mean width over the whole rim, so real holes in a long rim read zero,
and a turned body passes tier 3 with a wrong volume (7.538 for 7.266).

**The rule wanted.** The region is the whole torus only where each edge of its rim
runs, within the band and end to end, along other edges of that rim the other
way. An edge pair that does not decide leaves the count unresolved. No mean
width takes part in that verdict. Reuse a reading that the tree has for two edges
that share a run before you write one, and name in the body those you looked at.
Whatever count is two or more under both readings may be said.

- Findings 1, 2, 3, 4 and 5 are to be mended; 7 as you judge. Finding 6 is a pose.
- First see the reviewer's row red at `a414f9c613c`:
  `review_probe::two_turned_bands_with_small_holes_are_refused` on
  `scalar/review-a-torus-that-a-groove-only-touches`. It has not been seen red. Then
  it, or a tidier form, joins the suite and passes.
- Count by a generator of poses, over keels, coins and rods, right and turned: no
  turned body passes, and which sound ones are refused, against main.
- `crates/geom-brep/README.md` states the count's rule. If yours changes what
  that page decides, and not only its words, stop and report.

**Beside you:** PR 11343 (`scalar/a-torus-face-of-arcs-is-counted-by-its-closed-form`)
changes where the same census takes a face's area. It lands first.
