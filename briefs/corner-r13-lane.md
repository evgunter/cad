(ONEROUND orchestrator) Corner-readings lane: the round-13 build. Both designers agree on its shape (`round-13/A.md` and `round-13/B.md` on the fork branch @ 22952958fe6). Read both. The rule they share: the walk never leaves a cell, or part of one, inside a line's enclosure, so a cell beside a line ends at the enclosure's NEAR bound.

On `86914329a`, keep CR_SEAMSTART and CR_INNER and add these changes behind env gates, as before:
1. **The seam start, narrowed.** Start the window only at an edge the face uses twice on that axis. Drop the "first line held on it" fallback: with no such edge the window starts at 0. The start takes the seam line's bound nearest the face (its `.hi()` as the window's lower end), not its stored lower bound.
2. **The inner end** (CR_INNER), unchanged: the window ends at the inner bound of the copy one turn on.
3. **Near-end side readers, exact.** `line_on_side` reads a line ON the side only when the line's near end is at the side or beyond it. The cell-past-a-line reading takes every value at or past the far side (the min). These are main's formulas with `few_ulps` at zero: no slack and no width test. A posed line (Many) keeps its existing reading.
4. **The revolved-ball pin, restated.** Replace `assert!(receipt.splits > 0)` with direct assertions:
   - each lune's window on u is its own half turn and holds a point of its face (as `a_pole_cornered_balls_window…holds_its_face` does);
   - the receipt shows no cell of either lune read as outside, Missed or Vacuous (whichever field carries it);
   - the verdict holds.
   Prove the new pin with a mutant: shift one lune's sheet copy by a turn, and the pin must go red. Report the mutant's output.

Then run, locally and in this order, stopping to report at the first natural refusal:
- `a_nodes_corners_hold` (every leg, both scalars), the wedge–collar (all 5 poses, f64 and Interval), and the cone top's 30 legs;
- the three ball guards, the revolved ball (new pin), the rod ∪ mirrored and the pole-cornered window;
- **if clean:** the hosted slow set on a pushed probe branch (not `oneround/corner-readings`), and the eight bodies at the four ε, read past the pins, with the counts against main.

A risk to watch (B): near-end reads make more cuts at Interval, and each leaves a strip the width of the line. If any reader refuses such a strip (the zero-width guard returning `Local`), print it: the cell, its sides, which line, its width, and which reader.

For each item report pass or fail. For each failure, give the refused pair, the cell and its sides, and whether a wide line or a window end sits on a side. Report by send_message, under 60 lines.
