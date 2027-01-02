---
id: the-teapot-splits-its-spouts-circles-for-a-refusal-that-is-gone
kind: issue
title: The teapot writes its spout's round sections as circles split in four for a mesher refusal that is gone, and its Python twin does too
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11611
priority: P3
cost: E
---


`demos/tour/src/teapot.rs`, `spout_loft`, writes each round section as
`LoopProgram::CircleSplit` with `SPOUT_ARCS` = 4. The reason was that the
mesher refused the wall of a lofted `LoopProgram::Circle` at a crease.
That refusal is gone
(`work/tesslane/lofted-circle-sections-are-unmeshable-and-say-so-three-steps-late.md`,
closed 2026-10-20), and `crates/sweep/README.md` ("Where a loft's walls
are cut") says that today a lofted circle is four walls, which is what
the split makes by hand.

So a plain `LoopProgram::Circle` should build the same spout. From
reading, not run. To check: the exports of `teapot` and its parts against
the split form's, and the names that `src/teapot.rs` and
`tests/teapot_document.rs` read off the spout. `SPOUT_ARCS` then goes,
and so does its copy in `crates/pncad-py/tests/test_north_star.py`
(`SPOUT_ARCS`, "FOUR arcs so no lateral wall carries a C0 crease").

**Closed 2026-12-26.** Both write plain circles, and `SPOUT_ARCS` is gone
from both.
