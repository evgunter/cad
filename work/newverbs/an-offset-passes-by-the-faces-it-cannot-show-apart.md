---
id: an-offset-passes-by-the-faces-it-cannot-show-apart
kind: issue
title: An offset refuses only faces shown to cross, so where the engine cannot decide, or a face is a spline, a body that crosses itself is served
status: open
opened: 2026-12-27
priority: P0
cost: E
---

The public offset doors read the faces of what they made against each other
(`crates/topo/src/faces_moved_apart.rs`), as a draft does. A draft refuses
unless every pair is shown to meet only where it is joined. An offset
refuses only a pair that is shown to cross
(`ReplaceFaceError::MovedFacesMeet`), and passes the others by:

- a pair with a spline or fitted face, which is not asked. One such pair
  costs the engine up to 17 s, and none of the suite's answered that it
  crosses;
- a pair that the engine neither certifies nor shows to cross within
  `CROSSING_MAX_CELL_PAIRS` and `CROSSING_MAX_CELL_DEPTH`;
- every pair with a curved face, of a body whose rows are not completed or
  that is short of the facts the engine reads (`crate::geometric`).

So an offset can still answer `Ok` with a body that crosses itself there, and
tier 3 passes it. No such body is known: it follows from the reading.

Asked as a draft asks, the offset and shell rows of `sweep` lost 14 right
answers (2026-12-27): fitted rims, a curved loft's walls, a saddle's fit, a
hollow frustum. They wait on the engine's own rows, as the shell's switch
does (`work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`,
whose rows are the first to try again here). The at-rest gate
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`) would refuse the
rest at the finish.

Done when the offset doors ask as a draft does (`Wanted::ShownApart`), and
`Wanted` is gone.
