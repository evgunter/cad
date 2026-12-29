---
id: a-mate-angles-zero-direction-test-keys-on-the-squared-length
kind: issue
title: editor-core's mate solve decides a direction has no angle by its squared length, so a direction whose squares underflow reads undirected where Azimuth::is_undirected reads its angle
status: open
opened: 2026-12-14
priority: P3
cost: E
---


Found by the review of PR 9222 (`conic/axis-nearest`, CONIC,
2026-12-14).

**The site.** `editor-core` `mate/solve.rs` (about lines 152 to 158)
forms `geom::Azimuth::of(y, x)`. It tests
`!structure_nonzero(azimuth.length())` to decide that the direction has
no angle, then reads the point arm `(0, 0)` as zero.

**The defect.** Squaring `y` and `x` can underflow. A point direction
such as `(1e-170, 0)` then reads a zero length. Its point arm sends it
to `near`, which reads its angle, while an enclosure with the same
underflow reads the whole window.

PR 9222 made `geom`'s `Azimuth::is_undirected` the one rule for "no
angle to read": neither component held apart from zero, with no squares
formed. `Azimuth::near` and `principal_in` read that rule.

**The repair to weigh.** Read `azimuth.is_undirected()` here in place
of the length test, so the solver and the azimuth cannot disagree on an
underflowing direction. It is not measured whether any mate reaches
such a direction.

- 2026-12-26 — the same arm spells the whole window itself
  (`window.start().enclosure_hull(window.end()) + (y + x)·0`), where
  `Azimuth::near(window.centre())` answers it from `geom`'s one body
  (`Azimuth::undirected`, PR 11465). With the test above replaced, the whole
  match is that one call, the exact zero aside. Not done in PR 11465: an
  enclosure whose squares alone underflow would then read its angle, a
  narrower answer, and the two spellings of the ends round apart. (CURVE)
