---
id: winds-presumes-a-seam-link-that-limb-three-may-not-have-made
kind: issue
title: winds presumes that a closed chain's last piece meets its first, and limb 3 says nothing where it did not ask
status: open
opened: 2026-12-26
priority: P3
cost: E
---

`pair_section::winds` (module docs, "At the seam") walks a loop's chain as
a ring, so it needs the last box's piece to meet the first's. `one_arc`
and `one_arc_r3` (`crates/geom-brep/src/ssi/one_arc.rs`) ask that only
where the carrier's ends are not read apart, neither end box is a node's,
and, in the chart, the image closes. `Ok(())` does not say whether they
asked. An image that the caller cut at a seam (`piece_ends`,
`ssi/certify.rs`) is read chain by chain, so no link is asked across a cut
either: both sides only reach the carrier's point there within ε.

No wrong winding is known.

## Next

Have the proof return whether the link was made or was not asked, and let
`winds` refuse, or settle it another way, where it was not. The result
passes through every `Rung` and may refuse loops that carry today, so
measure that first. Left out of PR 11476 for that reason.
