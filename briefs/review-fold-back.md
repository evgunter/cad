# EMBEDCHART — review: fold-back

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8073, branch `embedchart/fold-back`.
- **Frozen head**: `7879c877be` (`git rev-parse origin/embedchart/fold-back`
  at your start; if it moved, review the head you fetched and say so).
- **Implementer brief**: `briefs/fold-back.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-corner-of-a-row-with-no-form-past-its-end-refuses-where-the-boundary-reads-it.md`.
- **Measure branch**: `origin/embedchart/fold-back-measure` (census
  door `TMP_GATE`, traces `TMP_RPE`, `TMP_SEP`; MEASUREMENT ONLY).
- **Probe branch**: `embedchart/fold-back-review-<your letter>`.

A corner whose curved edge `E` is a chart row with no form past its
vertex `V` (a projected row, `Pcurve::extends_past_span` false) is now
read on the boundary up to `V` and never past it, instead of refusing
`Structural`: by a new fold-back arm (the other edge `O` leaves onto
the face side and stays in the closed half on `E`'s side of `V`'s
column; `R` stops at that column), or by 8050's one run reached without
the continuation. The PR body states the soundness argument in four
steps and on `graph_read`'s doc.

## Claims to falsify

1. **Nothing of the face lies past `V`'s column in `R`.** The argument
   rests on: no wall beside the curve (`alone`/`beside_of`), no other
   run or turn-copy of `E` over the *unclipped* columns (`runs`, then
   `apart`), no other copy of `O` (`no_other_copy`), `E` monotone up to
   `V` (`monotone_run` with `stop`), and `O` decided onto the face side
   and staying in the closed half (`stays_behind`). Build a face that
   has a point in `R` past the column and see whether it certifies:
   `O` that advances by a sub-band step; `O` curved, bending back past
   the column; a second run of `E` re-entering just past the column; a
   periodic chart where a copy of `O` re-enters.
2. **`stays_behind` is a decision, not a value test.** A step exactly
   zero, `O` in `V`'s column, or a step decided against `onward` at
   `SELF_INTERSECTION_COLUMN`. Check that no `f64` read decides it, and
   that the column is `V`'s column as an interval, not a float.
3. **`toward` is the run's, never the span's end.** `onward = rising !=
   start`. Find an edge whose span end and run disagree (a reversed
   half-edge, a seam crossing) and check the direction.
4. **The graph separator stays within the span.** The PR says
   `edge_piece` stays in it for an open edge. Check that every face
   point left in `R` is over a column `E` crosses, and that the
   separator is signed only there.
5. **Closed forms are unchanged.** The PR measured the relaxation
   (`TMP_RELAX`) and filed it instead. Confirm no closed-form row moved
   and that the new arm is not reached by a row that has a form past
   `V`.
6. **The mutants go red.** The PR's mutant on "no wall beside" survives
   because `graph_beside` also refuses; it calls the check a stated
   defence. Confirm that, and write mutants the PR did not run,
   especially on `monotone_run`'s `stop`, `runs` over clipped columns,
   and `stays_behind`'s three cases one at a time.
7. **No `Crosses` became `Embedded`.** The census moves only the two
   cavities' cap × cone pairs (to Embedded) and nothing back. Confirm
   on bodies the PR did not ask. Build a pair near a stops-row corner
   that should read `Crosses` and check that it does.
8. **The §5 sweep.** Its blind spot is a row read past its span with a
   parameter computed elsewhere. Look there, and in readers outside
   `injective.rs` that take a vertex's parameter off another edge.

## Siblings

PRs 8049 (sphere-corner), 8052 (node-corner, in its fix pass) and 8053
(torus-wall-corner) are open and touch `injective.rs` near
`present_curved`, `graph_read` or `reading`. Note conflicts; do not
resolve them.

## Out of scope

- Main's reds: `ruled_region_rows` 30-against-29, and the off-axis
  sphere split cost (247 against 129), which its own unit is fixing.
- The cavities not building at `Interval` (filed on SHELL) and the
  whole hollows' `Budget { Depth }` on the outer cap × cone (EMBEDWALK).
