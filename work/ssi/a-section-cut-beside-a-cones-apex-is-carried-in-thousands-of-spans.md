---
id: a-section-cut-beside-a-cones-apex-is-carried-in-thousands-of-spans
kind: issue
title: A section that the region's ball cuts beside a cone's apex is carried in thousands of spans, 10 to 50 s each
status: open
opened: 2027-01-02
---

Found by the review of PR 12424 and measured with the PR that grades the steps
beside every apex (2027-01-02). Two cones, the apex of one on the other, and the
region's ball passing short of the apex by the distance given (pose `kk 26 1 1 0 1` of
`review/PR-12424/probes/r12424_cube.rs`, on `importgate/review-region-bounds`).
Control points of the arc that nears the apex, and the time to carry the section, in
an optimised build on a shared machine:

| ball short of the apex by | ε 1e-9 | ε 1.37e-12 |
|---|---|---|
| 1e-2 m | 128, 0.7 s | 395, 1.6 s |
| 1e-3 m | 153, 1.2 s | 410, 2.7 to 4 s |
| 1e-4 m | 333, 7 s | 827, 15 to 19 s |
| 3e-5 m | 774, 9 s | 3151, 18 to 22 s |
| 8e-6 m | 12 s | 3958, 34 to 42 s |
| 2e-6 m | desyncs | 53 s |

**The grading is not what costs.** With the grading out (`Apexes::outrun`,
`crates/geom-brep/src/ssi/march.rs`) the same poses take the same time at both ε. By
itself it adds steps as the logarithm of the distance, some ten for each factor of
ten. The count grows faster than that, by a factor of two to eight for each factor of
ten below 1e-3 m. Which reading asks for the shorter spans was not read: the
certificate's halvings (`ssi::refine`) are the likely place.

## Done when

It is shown which reading shortens the spans, and the count beside an apex grows no
faster than the grading needs, or the reason why it has to is written down.
