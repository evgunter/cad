---
id: the-pseudomanifold-check-runs-out-on-a-long-screws-edges
kind: issue
title: validate_pseudomanifold refuses a threaded rod of twelve turns or more, since the walk of two helical edges runs out of pieces
status: open
opened: 2026-12-24
priority: P1
cost: M
---

`topo::validate_pseudomanifold` on a body straight from `screw_sweep` (an
M6 x 1 rod, ε 1e-9): Ok at 5 and 8 turns, and refused at 12, 16 and 20 with
`CensusUnsupported`, whose cause is the meeting of two edges left
`Unsettled(Exhausted)`. No boolean is involved. A rod cut by one inherits
it, so at 20 turns that check cannot vouch for a cut body either. The finish
(`topo::finish`, `validate_geometric`) does not run it, and passes.

The two edges are helices of one screw, which keep a constant distance. The
walk that parts them (`geom_brep::curve_pair`) halves the pair until the
pieces are shorter than that distance, so its pieces grow with the turns,
and past about ten of them it spends `geom_core::bisect::PIECE_BUDGET`
(4096). This was read off the refusal and the budget, and not measured
inside the walk.

At ε 1e-6 the same check refuses the bare rod at three turns, on a gap that
it reads in band (`PairWalkRead::PairGap`). That one was not looked into.

**The answer is known from the section**, as
`the-self-crossing-check-reads-a-screw-wall-turn-by-turn` says of the walls:
two rows or struts of one screw meet only where the points that they carry
do. Raising the budget only moves the number of turns.

## Done when

The check passes on a rod and a spring of 40 turns, and on a tap cut at 20,
in a time that does not grow with the turns; and
`crates/sweep/tests/screw_walls_cut_square.rs` runs it at 20 turns, where it
runs only on the short ones today.
