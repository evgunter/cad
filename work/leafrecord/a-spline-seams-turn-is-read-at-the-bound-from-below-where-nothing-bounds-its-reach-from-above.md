---
id: a-spline-seams-turn-is-read-at-the-bound-from-below-where-nothing-bounds-its-reach-from-above
kind: issue
title: A spline seam's turn is read at the reach's bound from below where nothing bounds the reach from above
status: open
opened: 2026-12-27
priority: P2
cost: E
---

Found by the review of PR 11871, by reading; no example is known, and it is older than that PR.

`seam_face_reading` (`crates/geom-brep/src/dihedral.rs:1522`, `turn_over`) reads whether a closed
spline chart's two ends have one normal, levered at the reach's bound from above. A Zero passes,
and a definite turn is refused as a crease. **Where nothing bounds the reach from above it takes
the bound from below instead**, and a Zero there says nothing of a longer reach.
`decide_past_a_zero` refuses in that case (`crates/geom-brep/src/reach.rs`).

So a run whose cover bounds nothing could read the seam smooth where another, with its cover,
reads a crease, and nothing on the record says that the lever was the shorter.

**Done when** a turn that is a Zero with no bound from above is refused as `decide_past_a_zero`
refuses it, or the reason that it may stand is said at the function, with a row.
