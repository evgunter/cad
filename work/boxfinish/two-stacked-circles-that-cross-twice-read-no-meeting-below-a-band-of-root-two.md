---
id: two-stacked-circles-that-cross-twice-read-no-meeting-below-a-band-of-root-two
kind: issue
title: Two circles one over the other that cross twice read Ok(0) at a band of 1.2: with nothing found the touch is asked in the plane alone
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found in the second read of PR 10287. A wrong answer on main (`d5dadc670a`) as on
that PR, at `f64`, in both orders, and only below the shipped ratio of the band:
the crossings are lost for `e/z` under about `1.41`.

One circle lies `0.9 ε` over the plane of another, and a sliver `0.9 ε` deep lies
between their two crossings. At the sliver's extreme they are `1.27 ε` apart.

- With nothing found, `crates/geom-brep/src/curve_pair/pose.rs` `all_roots` reads
  that extreme zero in the plane alone (`EdgePairPose::Extreme`, `harmonic_roots`)
  and offers one touch there. Past a band of `1.2`, that reads off, and the pair
  answers `Ok(0)`.
- With a meeting found, `owed` reads the same extreme with the height at it.

So one question has two askers. A line's touch is read with its height
(`zero_proof`), and gives both roots where that is not within the zero.

**Owed:** one touch question, the height in it, for the circles with nothing found
too, and both roots where it does not hold.

**Closes when** `two_stacked_circles_crossings_are_not_lost_to_a_touch` is a row
and green (the branch `review/one-root-1`,
`crates/geom-brep/src/curve_pair/one_root_review_2_rows.rs`).
