---
id: an-elbow-cut-on-its-inner-side-far-round-the-bend-is-undecided-at-rest
kind: issue
title: An elbow cut on its inner side to 0.8 rad of a 1 rad bend leaves a body that the census cannot decide
status: open
priority: P3
opened: 2026-12-29
---

An elbow (a circle of radius 0.25 swept along a line of 1 and then round a ring of radius
1 through 1 rad) less what lies at x > 0.1, from 0.2 below the joint to the plane through
the bend's axis at 0.8 rad. The subtraction answers a body, and tier 3' finds
`CensusUndecidable` between two of its curved faces ("a curved face of one is within reach
of the other, and the kernel cannot yet tell whether curved..."). It is so on main at
`19e14d6803` too, at 1e-9. Cut to 0.2 rad the same body is decided. Found by the review of PR
12243 (`crates/sweep/review_12243/rev12243.rs` on `splice/review-12243`, set `sizes`).
