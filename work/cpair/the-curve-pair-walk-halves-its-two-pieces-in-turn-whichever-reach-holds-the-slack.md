---
id: the-curve-pair-walk-halves-its-two-pieces-in-turn-whichever-reach-holds-the-slack
kind: issue
title: The curve-pair walk halves its two pieces in turn, whichever piece's reach keeps them from parting
status: closed
opened: 2026-11-22
priority: P2
cost: E
closed: 2026-12-24
---


Found by BOXFINISH's sweep for the shape its split unit fixed in `editor_core::drive` (`work/boxfinish/a-drive-splits-a-box-along-a-variable-its-undecided-node-does-not-read.md`): a refinement step chosen without asking what the undecided thing depends on. **Read, not measured**: the choice rule below is quoted from the code; that splits are wasted is an argument from what the test reads, and no cell count was taken. (BOXFINISH split-reads lane)

- **`curve_pair::walk`'s `meet`** (`Piece::halves`): the shallower piece is halved first, ties to `a`,
  unless one has stopped. `pieces_apart` reads both reaches; where one span is much longer or faster
  than the other the walk still alternates.

## Measured: it spends the budget on two spans a millimetre apart (2026-12-22, BOXFINISH, PR 9750)

PR 9750's slow set (run 51110445011) drew two spans of one degree-1 spline
that refuse `Unsettled::Exhausted`, and lie `1.2e-3` m apart: draw 23 of
`one_spline_fuzz`, `CAD_FUZZ_SEED=0xa47cd1f94c94352a CAD_FUZZ_EFFORT=1` at
commit `47b00e9a4`. One span is about 2 cm long and the other about 3 m. The
walk cuts the short one as finely as the long one, so each piece of the long
span is held against thousands of the short's. Main `126147c7d6` refuses it
too, in the same order only.

| the copies' lift | rule | short span first | long span first |
|---|---|---|---|
| `1e-7` | shallower first, as now | 2,051 halvings, exhausted | 1,482, no meeting |
| `1e-7` | the longer reach first | 59, no meeting | 59, no meeting |
| `1e-3` | shallower first, as now | 2,052, exhausted | 1,264, no meeting |
| `1e-3` | the longer reach first | 50, no meeting | 50, no meeting |

The second rule was a local edit of the one line that chooses, tried on this
pair alone. It moves the pieces of every walk, so the counts the rows pin
(`one_spline_rows`, `a_boxed_rail_meets_the_edge_it_ends_on_at_a_cost_its_pieces_set`)
and the answers near the band want re-reading with it.

`one_spline_fuzz` lets a pair of clear spans refuse on the budget once a run
for this row, and on nothing else; that allowance goes with the fix.

## Closed (2026-12-24)

The walk halves the longer of the two pieces first, each piece's length
read at its own spans' speed, and stops both at a size read off the two
pieces' own curvature. `one_spline_fuzz`'s allowance is gone: a pair of
clear spans no longer refuses, at the draw above (`CAD_FUZZ_SEED=0xa47cd1f94c94352a`)
or at any of the seeds run since. The counts that `one_spline_rows` pins still hold.
`spans_of_uneven_speed_beside_each_other_read_clear` is the row for it.
