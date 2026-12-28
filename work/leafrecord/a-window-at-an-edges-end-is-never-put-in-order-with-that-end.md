---
id: a-window-at-an-edges-end-is-never-put-in-order-with-that-end
kind: issue
title: An undecided window at an edge's end has its far end exactly Kε from it, so the two are never put in order and the pieces beside the window are not read
status: open
opened: 2026-12-27
priority: P3
cost: E
---


`read_boundary` (`crates/topo/src/boolean/overlap.rs:1140`) sorts an edge's ends with the ends of every undecided
window on it (`Located::cuts`), and then reads each piece between two cuts, with a reading of its own for a piece that a
window reaches (`undecided_over`, line 1147). A window at an edge's end is held to at least `Kε` long (`held_to`,
`crates/geom-brep/src/curve_face.rs:706`), so its two ends stand exactly `Kε` apart, and `sort_params` reads that as
in band (`OverlapRead::CutOrder`, −1.0e-8 to rounding at ε 1e-9). The sort refuses, and no piece of that edge is read.

**What it costs.** An answer that a piece away from the window, or strictly inside, would have given. No document that
loses one is known. It is no fault at a settled member: a window is there only where a meeting is undecided. In the
documents of `a-corner-typed-in-rounded-coordinates-reads-off-its-line-by-the-square-of-the-box.md`, 25 members at `f64`
leave nothing open, and the box at ±1e-4 leaves three of these beside the undecided meeting (main `a052cc0092d`). The
way there is by reading; the window itself was not printed.

**What would show the loss, and the next step**: a pair of faces with a line's end in an undecided window, where a
piece beside the window answers. If there is one, put a window's
own two ends in order as the window gives them, and ask the band only of cuts that come from two places.
